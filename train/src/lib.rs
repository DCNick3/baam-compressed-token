use std::{collections::HashMap, hash::Hash};

use counter::Counter;
use itertools::Itertools;

struct Alphabet {
    alphabet: Vec<String>,
    reverse_lookup: HashMap<String, u32>,
}

impl Alphabet {
    pub fn new() -> Self {
        Self {
            alphabet: Vec::new(),
            reverse_lookup: HashMap::new(),
        }
    }

    pub fn insert(&mut self, s: String) -> u32 {
        let index = self.alphabet.len() as u32;
        self.alphabet.push(s.clone());
        self.reverse_lookup.insert(s, index);
        index
    }

    pub fn lookup(&self, s: &str) -> Option<u32> {
        self.reverse_lookup.get(s).copied()
    }

    pub fn decode(&self, sequence: &[u32]) -> String {
        let mut result = String::new();
        for &token in sequence {
            result.push_str(&self.alphabet[token as usize]);
        }
        result
    }

    fn len(&self) -> usize {
        self.alphabet.len()
    }
}

struct Word {
    #[allow(unused)] // this is for debugging
    original: String,
    tokens: Vec<u32>,
}

struct Counterer<T: Hash + Eq>(Counter<T, u32>);

impl<T: Hash + Eq + Clone + Ord> Counterer<T> {
    pub fn new() -> Self {
        Self(Counter::new())
    }

    pub fn get(&self, v: T) -> u32 {
        self.0[&v]
    }

    pub fn inc_by(&mut self, v: T, by: u32) {
        self.0[&v] += by;
    }

    pub fn inc(&mut self, v: T) {
        self.inc_by(v, 1);
    }

    pub fn dec_by(&mut self, v: T, by: u32) -> u32 {
        let count_storage = &mut self.0[&v];
        let new_count = count_storage.checked_sub(by).unwrap();
        *count_storage = new_count;
        if new_count == 0 {
            self.0.remove(&v);
        }
        new_count
    }

    pub fn dec(&mut self, v: T) -> u32 {
        self.dec_by(v, 1)
    }

    pub fn remove(&mut self, v: T) -> u32 {
        self.0.remove(&v).unwrap_or_default()
    }

    pub fn top(&self) -> Option<(T, u32)> {
        self.0.k_most_common_ordered(1).into_iter().next()
    }
}

fn onegram_counts(words: &[Word]) -> Counterer<u32> {
    let mut res = Counterer::new();

    for word in words {
        for &token in &word.tokens {
            res.inc(token);
        }
    }

    res
}

fn twogram_counts(words: &[Word]) -> Counterer<[u32; 2]> {
    let mut res = Counterer::new();

    for word in words {
        for (left, right) in word.tokens.iter().copied().tuple_windows::<(_, _)>() {
            res.inc([left, right]);
        }
    }

    res
}

struct Bpe {
    alphabet: Alphabet,
    dead_tokens: u32,
    words: Vec<Word>,
    onegrams: Counterer<u32>,
    twograms: Counterer<[u32; 2]>,
    // this is a hashmap ^
    // not ideal, we want a quick "top 1" query
}

impl Bpe {
    fn merge(&mut self, twogram: [u32; 2]) {
        let twople = (twogram[0], twogram[1]);

        // 1. add it to the alphabet
        let s = self.alphabet.decode(&twogram);
        let token = self.alphabet.insert(s);

        // 2. remove the tuple counter entry (it'll all be replaced)
        let twogram_count = self.twograms.remove(twogram);

        // 3. update onegram counters
        if self.onegrams.dec_by(twogram[0], twogram_count) == 0 {
            self.dead_tokens += 1;
        }
        if self.onegrams.dec_by(twogram[1], twogram_count) == 0 {
            self.dead_tokens += 1;
        }
        self.onegrams.inc_by(token, twogram_count);

        // 3. replace it in words & update counters accordingly
        for word in &mut self.words {
            while let Some(position) = word
                .tokens
                .iter()
                .copied()
                .tuple_windows::<(_, _)>()
                .position(|v| v == twople)
            {
                // remove the twograms that are gonna be deleted
                // (do not include the twogram itself, it was removed above already)
                if position > 0 {
                    // left
                    let twogram = [word.tokens[position - 1], word.tokens[position]];
                    self.twograms.dec(twogram);
                }
                if position < word.tokens.len() - 2 {
                    // right
                    let twogram = [word.tokens[position + 1], word.tokens[position + 2]];
                    self.twograms.dec(twogram);
                }

                assert_eq!(word.tokens.remove(position), twogram[0]);
                word.tokens[position] = token;

                // add the newly-formed twograms
                if position > 0 {
                    // left
                    let twogram = [word.tokens[position - 1], word.tokens[position]];
                    self.twograms.inc(twogram);
                }
                if position < word.tokens.len() - 1 {
                    // right
                    let twogram = [word.tokens[position], word.tokens[position + 1]];
                    self.twograms.inc(twogram);
                }
            }
        }

        // let recomputed_twograms = twogram_counts(&self.words);
        // assert_eq!(
        //     self.twograms.most_common_ordered(),
        //     recomputed_twograms.most_common_ordered()
        // );
    }
}

pub struct TokenInfo {
    pub value: String,
    pub frequency: u32,
}

pub struct TokenVocabResults {
    pub tokens: Vec<String>,
    pub token_hist: Vec<u32>,
    pub token_cdf: Vec<u32>,
    pub length_hist: Vec<u32>,
    pub length_cdf: Vec<u32>,
}

fn length_cdf(words: &[Word], max_len: u32) -> (Vec<u32>, Vec<u32>) {
    let mut histogram = vec![1; max_len as usize];

    for word in words {
        let len = word.tokens.len();

        // if histogram.len() <= len {
        //     histogram.resize(len + 1, 0);
        // }
        histogram[len] += 1;
    }

    // make it a CDF (cumulative sum)
    let mut cdf = Vec::with_capacity(histogram.len());
    let mut sum = 0;
    for &val in &histogram {
        sum += val;
        cdf.push(sum);
    }

    (histogram, cdf)
}

pub fn make_token_vocab(
    string_words: Vec<String>,
    target_vocab_size: u32,
    max_len: u32,
) -> TokenVocabResults {
    let mut alphabet = Alphabet::new();

    // init alphabet with ascii
    let mut ascii_tokens = Vec::new();
    for c in 0x20..0x7f {
        let c = std::char::from_u32(c).unwrap();
        ascii_tokens.push(alphabet.insert(c.to_string()));
    }

    let mut words = Vec::new();

    for s in string_words {
        let mut tokens = Vec::with_capacity(s.chars().count());
        for c in s.chars() {
            // this is quite heavy...
            let c = c.to_string();
            tokens.push(alphabet.lookup(&c).unwrap())
        }

        words.push(Word {
            original: s,
            tokens,
        })
    }

    let twograms = twogram_counts(&words);
    let onegrams = onegram_counts(&words);

    let mut bpe = Bpe {
        alphabet,
        dead_tokens: 0,
        words,
        twograms,
        onegrams,
    };

    while bpe.alphabet.len() as u32 - bpe.dead_tokens < target_vocab_size {
        let (tuple, _frequency) = bpe.twograms.top().unwrap();
        // let decoded = bpe.alphabet.decode(&tuple);
        // println!("Merging `{}`", decoded);
        bpe.merge(tuple);
    }

    // let recomputed_twograms = twogram_counts(&bpe.words);
    // assert_eq!(
    //     bpe.twograms.most_common_ordered(),
    //     recomputed_twograms.most_common_ordered()
    // );
    // let recomputed_onegrams = onegram_counts(&bpe.words);
    // assert_eq!(
    //     bpe.onegrams.most_common_ordered(),
    //     recomputed_onegrams.most_common_ordered()
    // );

    // make sure ascii is always included into the vocab
    for token in ascii_tokens {
        bpe.onegrams.inc(token);
    }

    let mut tokens = Vec::new();
    let mut token_hist = Vec::new();
    let mut token_cdf = Vec::new();

    let mut sum = 0;

    for (token, value) in (0..).zip(bpe.alphabet.alphabet) {
        let frequency = bpe.onegrams.get(token);

        if frequency == 0 {
            continue;
        }

        sum += frequency;

        tokens.push(value);
        token_hist.push(frequency);
        token_cdf.push(sum);
    }

    // for (token, count) in bpe.onegrams.k_most_common_ordered(100) {
    //     println!("{}: {}", bpe.alphabet.decode(&[token]), count);
    // }

    let (length_hist, length_cdf) = length_cdf(&bpe.words, max_len);

    TokenVocabResults {
        tokens,
        token_hist,
        token_cdf,
        length_hist,
        length_cdf,
    }
}
