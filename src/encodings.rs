use std::convert::Infallible;

use arithmetic_coding_core::fixed_length;

use crate::{
    bit_io::{BitRead, BitWrite},
    codec::{Decoder, Encoder},
    context::CodecContext,
    jwt::JwtInfo,
    models,
};

const PRECISION: u32 = 33;

#[derive(Debug, thiserror::Error)]
pub enum EncodeError {
    #[error("programmer error")]
    ProgrammerError,

    #[error("tokenization error")]
    Tokenization(#[from] crate::nlp::TokenizationError),
    #[error("subject length out of range")]
    SubjectLengthOutOfRange(#[from] models::subject_length::OutOfRangeError),
    #[error("time out of range")]
    TimeOutOfRange(#[from] models::time::OutOfRangeError),
}

impl From<Infallible> for EncodeError {
    fn from(value: Infallible) -> Self {
        match value {}
    }
}
impl<T> From<fixed_length::Error<T>> for EncodeError
where
    T: std::error::Error,
    EncodeError: From<T>,
{
    fn from(value: fixed_length::Error<T>) -> Self {
        match value {
            fixed_length::Error::UnexpectedEof | fixed_length::Error::UnexpectedSymbol => {
                EncodeError::ProgrammerError
            }
            fixed_length::Error::Value(v) => Self::from(v),
        }
    }
}

pub fn encode_jwt_info<W: BitWrite>(
    writer: &mut W,
    info: &JwtInfo,
    ctx: &CodecContext,
) -> Result<(), EncodeError> {
    let mut encoder = Encoder::new(writer, PRECISION);
    encoder.encode_one(models::signature_type::new(), info.signature.ty())?;

    encoder.encode_one(
        models::environment::new(ctx.environments.count()),
        info.environment,
    )?;

    encoder.encode_one(models::time::new(), info.time)?;

    let subject_tokens = ctx.tokenizer.tokenize(&info.subject)?;

    encoder.encode_one(
        models::subject_length::new(&ctx.subject_length_cdf),
        subject_tokens.len() as u32,
    )?;

    encoder.encode_seq(
        models::subject::new(&ctx.token_cdf, subject_tokens.len()),
        &subject_tokens,
    )?;

    encoder.encode_seq(
        models::fixed_bytes::new(info.signature.len()),
        info.signature.bytes(),
    )?;

    encoder.flush();

    Ok(())
}

pub fn decode_jwt_info<R: BitRead>(reader: &mut R, ctx: &CodecContext) -> JwtInfo {
    let mut decoder = Decoder::new(reader, PRECISION);

    let signature_type = decoder.decode_one(models::signature_type::new());
    let environment = decoder.decode_one(models::environment::new(ctx.environments.count()));
    let time = decoder.decode_one(models::time::new());
    let subject_length = decoder.decode_one(models::subject_length::new(&ctx.subject_length_cdf));

    let subject_tokens = decoder.decode_seq(models::subject::new(
        &ctx.token_cdf,
        subject_length as usize,
    ));
    let subject = ctx.tokenizer.decode(&subject_tokens);

    let signature = decoder.decode_seq(models::fixed_bytes::new(signature_type.len()));
    let signature = signature_type
        .with_data(&signature)
        .expect("BUG: invalid signature length");

    JwtInfo {
        environment,
        time,
        subject,
        signature,
    }
}

pub fn encode_subject<W: BitWrite>(
    writer: &mut W,
    subject: &str,
    ctx: &CodecContext,
) -> Result<(), EncodeError> {
    let mut encoder = Encoder::new(writer, PRECISION);
    let subject_tokens = ctx.tokenizer.tokenize(&subject)?;

    encoder.encode_one(
        models::subject_length::new(&ctx.subject_length_cdf),
        subject_tokens.len() as u32,
    )?;

    encoder.encode_seq(
        models::subject::new(&ctx.token_cdf, subject_tokens.len()),
        &subject_tokens,
    )?;

    encoder.flush();

    Ok(())
}

pub fn decode_subject<R: BitRead>(bitreader: &mut R, ctx: &CodecContext) -> String {
    let mut decoder = Decoder::new(bitreader, PRECISION);

    let subject_length = decoder.decode_one(models::subject_length::new(&ctx.subject_length_cdf));

    let subject_tokens = decoder.decode_seq(models::subject::new(
        &ctx.token_cdf,
        subject_length as usize,
    ));

    ctx.tokenizer.decode(&subject_tokens)
}
