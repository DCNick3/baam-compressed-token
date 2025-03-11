use trie_rs::map::Trie;

#[derive(Debug, thiserror::Error)]
#[error("Subject name contains unsupported characters")]
pub struct TokenizationError;

#[derive(Debug)]
pub struct Tokenizer {
    tokens: &'static [&'static str],
    trie: Trie<u8, u32>,
}

impl PartialEq for Tokenizer {
    fn eq(&self, other: &Self) -> bool {
        self.tokens == other.tokens
    }
}

impl Eq for Tokenizer {}

impl Tokenizer {
    pub fn new(tokens: &'static [&'static str]) -> Self {
        let mut trie_builder = trie_rs::map::TrieBuilder::new();
        for (token, &value) in (0u32..).zip(tokens) {
            trie_builder.push(value, token);
        }
        let trie = trie_builder.build();

        Self { tokens, trie }
    }

    pub fn tokenize(&self, mut word: &str) -> Result<Vec<u32>, TokenizationError> {
        let mut tokens = Vec::new();

        while !word.is_empty() {
            let mut candidate = None;

            for (prefix, &token) in self.trie.common_prefix_search::<String, _>(word) {
                match &candidate {
                    None => candidate = Some((prefix, token)),
                    Some((old_prefix, _)) => {
                        if old_prefix.len() < prefix.len() {
                            candidate = Some((prefix, token))
                        }
                    }
                }
            }

            let (prefix, token) = candidate.ok_or(TokenizationError)?;

            tokens.push(token);
            word = &word[prefix.len()..];
        }

        Ok(tokens)
    }

    pub fn decode(&self, tokens: &[u32]) -> String {
        let mut result = String::new();

        for &token in tokens {
            result += self.tokens[token as usize];
        }

        result
    }
}
