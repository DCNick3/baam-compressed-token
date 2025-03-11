use crate::{
    CodecContext,
    base45ish::{Base45ishDecoder, Base45ishEncoder},
    context::{EnvironmentInfo, EnvironmentInfos},
    encodings::{decode_jwt_info, decode_subject, encode_jwt_info, encode_subject},
    jwt::{JwtInfo, ParsedJwt, signature::Signature},
    nlp::Tokenizer,
};

fn get_words() -> Vec<String> {
    std::fs::read_to_string("dataset/emails-final.csv")
        .unwrap()
        .lines()
        .skip(1)
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
}

fn make_context() -> CodecContext {
    let environments = EnvironmentInfos {
        infos: vec![
            EnvironmentInfo {
                key_id: "baam.tatar/dev".to_string(),
                issuer: "baam.tatar/dev".to_string(),
                audience: "baam.tatar/dev/login".to_string(),
            },
            EnvironmentInfo {
                key_id: "baam.tatar/sta".to_string(),
                issuer: "baam.tatar/sta".to_string(),
                audience: "baam.tatar/sta/login".to_string(),
            },
            EnvironmentInfo {
                key_id: "baam.tatar/prod".to_string(),
                issuer: "baam.tatar/prod".to_string(),
                audience: "baam.tatar/prod/login".to_string(),
            },
        ],
    };

    let words = get_words();

    let result = train::make_token_vocab(words.clone(), 0x200, 0x80);

    let tokens = result
        .tokens
        .into_iter()
        .map(|t| t.leak() as &str)
        .collect::<Vec<_>>()
        .leak();

    let tokenizer = Tokenizer::new(tokens);

    let res = CodecContext {
        environments: environments.clone(),
        tokenizer,
        subject_length_cdf: result.length_cdf.leak(),
        token_cdf: result.token_cdf.leak(),
    };

    assert_eq!(res, CodecContext::with_static_data(environments));

    res
}

#[test]
fn subject_roundtrip_all() {
    let ctx = make_context();
    let words = get_words();

    let mut lens = Vec::new();

    for word in &words {
        let mut writer = Base45ishEncoder::new();
        encode_subject(&mut writer, &word, &ctx).unwrap();
        let mut encoded = String::new();
        writer
            .finish(&mut encoded)
            .expect("too much data to encode");

        lens.push(encoded.len());

        let mut reader =
            Base45ishDecoder::new(encoded.as_bytes()).expect("too much data to decode");

        let decoded = decode_subject(&mut reader, &ctx);

        assert_eq!(word, &decoded);
    }

    dbg!(&lens);
    dbg!(lens.iter().max().unwrap());
}

#[test]
fn token_roundtrip() {
    let original_token = "eyJhbGciOiJFUzI1NiIsImtpZCI6ImJhYW0udGF0YXIvZGV2IiwidHlwIjoiSldUIn0.eyJhdWQiOiJiYWFtLnRhdGFyL2Rldi9sb2dpbiIsImlzcyI6ImJhYW0udGF0YXIvZGV2IiwiZXhwIjoxNzQxNjM4NDU4LCJzdWIiOiJuLnN0cnlnaW5AaW5ub3BvbGlzLnVuaXZlcnNpdHkifQ.a0Qybm-58B2QerQO5HM29CTWhj8QzyID2rypjAATD1dbEpnK8dILEu0zd34ZFmpXlzZEgKo_j_h8dqijvVN5Wg";

    let ctx = make_context();

    let jwt = ParsedJwt::parse(original_token).unwrap();
    let info = JwtInfo::from_jwt(&ctx.environments, jwt).unwrap();

    dbg!(&info);

    let mut writer = Base45ishEncoder::new();
    encode_jwt_info(&mut writer, &info, &ctx).unwrap();
    let mut encoded = String::new();
    writer
        .finish(&mut encoded)
        .expect("too much data to encode");

    let mut reader = Base45ishDecoder::new(encoded.as_bytes()).expect("too much data to decode");

    let decoded = decode_jwt_info(&mut reader, &ctx);

    assert_eq!(info, decoded);

    dbg!(encoded.len());
    dbg!(encoded);

    let jwt = info.into_jwt(&ctx.environments);
    let reencoded_token = jwt.serialize();

    assert_eq!(original_token, reencoded_token);
}

#[test]
fn info_roundtrip_all() {
    let ctx = make_context();
    let words = get_words();

    let mut lens = Vec::new();

    for word in &words {
        let info = JwtInfo {
            environment: 0,
            time: 1741638458,
            subject: word.clone(),
            signature: Signature::ES256([
                107, 68, 50, 110, 111, 185, 240, 29, 144, 122, 180, 14, 228, 115, 54, 244, 36, 214,
                134, 63, 16, 207, 34, 3, 218, 188, 169, 140, 0, 19, 15, 87, 91, 18, 153, 202, 241,
                210, 11, 18, 237, 51, 119, 126, 25, 22, 106, 87, 151, 54, 68, 128, 170, 63, 143,
                248, 124, 118, 168, 163, 189, 83, 121, 90,
            ]),
        };

        let mut writer = Base45ishEncoder::new();
        encode_jwt_info(&mut writer, &info, &ctx).unwrap();
        let mut encoded = String::new();
        writer
            .finish(&mut encoded)
            .expect("too much data to encode");

        lens.push(encoded.len());

        let mut reader =
            Base45ishDecoder::new(encoded.as_bytes()).expect("too much data to decode");

        let decoded = decode_jwt_info(&mut reader, &ctx);

        assert_eq!(info, decoded);
    }

    dbg!(&lens);
    dbg!(lens.iter().max().unwrap());
}

#[test]
fn info_roundtrip_new_subjects() {
    let ctx = make_context();
    let spicy_words = [
        "@@@@@@@*(#&$*#&*$&#*$&*#&$*&#***#&",
        "aboba!aboba!aboba!aboba!aboba!aboba!",
        // this returns a tokenization error (by design)
        // "Я гей",
        "srinivas.kandagatla@linaro.org",
        "b.kolobukhin@innopolis.university",
    ];

    let mut lens = Vec::new();

    for word in spicy_words {
        let info = JwtInfo {
            environment: 0,
            time: 1741638458,
            subject: word.to_string(),
            signature: Signature::ES256([
                107, 68, 50, 110, 111, 185, 240, 29, 144, 122, 180, 14, 228, 115, 54, 244, 36, 214,
                134, 63, 16, 207, 34, 3, 218, 188, 169, 140, 0, 19, 15, 87, 91, 18, 153, 202, 241,
                210, 11, 18, 237, 51, 119, 126, 25, 22, 106, 87, 151, 54, 68, 128, 170, 63, 143,
                248, 124, 118, 168, 163, 189, 83, 121, 90,
            ]),
        };

        let mut writer = Base45ishEncoder::new();
        encode_jwt_info(&mut writer, &info, &ctx).unwrap();
        let mut encoded = String::new();
        writer
            .finish(&mut encoded)
            .expect("too much data to encode");

        lens.push(encoded.len());

        let mut reader =
            Base45ishDecoder::new(encoded.as_bytes()).expect("too much data to decode");

        let decoded = decode_jwt_info(&mut reader, &ctx);

        assert_eq!(info, decoded);
    }

    dbg!(&lens);
    dbg!(lens.iter().max().unwrap());
}

#[test]
fn test_tokenization() {
    let ctx = make_context();

    let words = get_words();

    for word in &words {
        let tokens = ctx.tokenizer.tokenize(word).unwrap();
        let decoded = ctx.tokenizer.decode(&tokens);
        assert_eq!(word, &decoded);
    }

    // none of these words are in the bible (our dataset)
    let spicy_words = [
        "@@@@@@@",
        "!(*@(!*@(!@(*",
        "aboba!",
        "zzzzzzzzzzzzz+---230xkj@",
        "b.kolobukhin@innopolis.university",
    ];

    for word in &spicy_words {
        let tokens = ctx.tokenizer.tokenize(word).unwrap();
        let decoded = ctx.tokenizer.decode(&tokens);

        println!("{}: {:?}", word, tokens);

        assert_eq!(word, &decoded);
    }
}

#[test]
fn token_roundtrip_e2e() {
    let original_token = "eyJhbGciOiJFUzI1NiIsImtpZCI6ImJhYW0udGF0YXIvZGV2IiwidHlwIjoiSldUIn0.eyJhdWQiOiJiYWFtLnRhdGFyL2Rldi9sb2dpbiIsImlzcyI6ImJhYW0udGF0YXIvZGV2IiwiZXhwIjoxNzQxNjM4NDU4LCJzdWIiOiJuLnN0cnlnaW5AaW5ub3BvbGlzLnVuaXZlcnNpdHkifQ.a0Qybm-58B2QerQO5HM29CTWhj8QzyID2rypjAATD1dbEpnK8dILEu0zd34ZFmpXlzZEgKo_j_h8dqijvVN5Wg";

    let ctx = make_context();

    let compressed = crate::compress_jwt(&ctx, original_token).unwrap();

    dbg!(&compressed);

    let decompressed = crate::decompress_jwt(&ctx, &compressed).unwrap();

    assert_eq!(original_token, decompressed);
}
