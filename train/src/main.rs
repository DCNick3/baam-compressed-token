use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use train::TokenVocabResults;

fn gen_tokens(tokens: &[String]) -> TokenStream {
    let tokens = tokens.iter().map(|t| t.as_str());
    quote! {
        pub const TOKENS: &[&str] = &[
            #(#tokens),*
        ];
    }
}

fn gen_cdf(ident: Ident, values: &[u32]) -> TokenStream {
    let values = values.iter().copied();
    quote! {
        pub const #ident: &[u32] = &[
            #(#values),*
        ];
    }
}

fn codegen(tokens: &[String], token_cdf: &[u32], length_cdf: &[u32]) -> TokenStream {
    let mut output = TokenStream::new();

    let tokens = gen_tokens(tokens);
    let token_cdf = gen_cdf(format_ident!("TOKEN_CDF"), token_cdf);
    let length_cdf = gen_cdf(format_ident!("LENGTH_CDF"), length_cdf);
    output.extend(quote! {
        #tokens
        #token_cdf
        #length_cdf
    });

    output
}

fn main() {
    let csv_path = std::env::args().skip(1).next().unwrap();

    let words = std::fs::read_to_string(csv_path)
        .unwrap()
        .lines()
        .skip(1)
        .map(|v| v.to_string())
        .collect::<Vec<_>>();

    let vocab_size = 0x200;
    let max_len = 0x80;
    let TokenVocabResults {
        tokens,
        token_hist: _,
        token_cdf,
        length_hist: _,
        length_cdf,
    } = train::make_token_vocab(words, vocab_size, max_len);

    let code = codegen(&tokens, &token_cdf, &length_cdf);

    // println!("{}", code);

    let code =
        prettyplease::unparse(&syn::parse2(code).expect("Failed to parse the generated code"));

    println!("{}", code);
}
