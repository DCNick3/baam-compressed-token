use std::convert::Infallible;

use arithmetic_coding::{decoder::Stream as Decoder, encoder::Stream as Encoder, fixed_length};
use bitstream_io::{BitReader, BitWrite, BitWriter, LittleEndian};

use crate::{
    base45ish::{Base45ishDecoder, Base45ishEncoder, PAYLOAD_BYTES, STORAGE_BYTES},
    context::CodecContext,
    jwt::JwtInfo,
    models,
};

impl<E: std::error::Error> From<arithmetic_coding::Error<E>> for EncodeError
where
    Self: From<E>,
{
    fn from(e: arithmetic_coding::Error<E>) -> Self {
        match e {
            arithmetic_coding::Error::Precision(_) => Self::ProgrammerError,
            arithmetic_coding::Error::Io(e) => Self::Io(e),
            arithmetic_coding::Error::ValueError(e) => Self::from(e),
        }
    }
}

const PRECISION: u32 = 33;

#[derive(Debug, thiserror::Error)]
pub enum EncodeError {
    #[error("token buffer capacity exceeded")]
    Io(#[from] std::io::Error),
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

// The first coded bit is the least significant bit of the base-45 integer.
// Padding a partial byte therefore leaves its numeric value unchanged.
fn write_message(
    writer: &mut Base45ishEncoder,
    write: impl FnOnce(&mut Encoder<u64, BitWriter<&mut [u8], LittleEndian>>) -> Result<(), EncodeError>,
) -> Result<(), EncodeError> {
    let mut bytes = [0u8; STORAGE_BYTES];
    let mut encoder = Encoder::new(
        PRECISION,
        BitWriter::endian(&mut bytes[..PAYLOAD_BYTES], LittleEndian),
    )
    .map_err(|_| EncodeError::ProgrammerError)?;
    write(&mut encoder)?;
    let mut bits = encoder.finish_with_implicit_zeros()?;
    if bits.writer().is_some_and(|remaining| remaining.is_empty()) {
        return Err(std::io::Error::from(std::io::ErrorKind::WriteZero).into());
    }
    bits.byte_align()?;
    writer.set_bytes(&bytes);

    Ok(())
}

pub fn encode_jwt_info(
    writer: &mut Base45ishEncoder,
    info: &JwtInfo,
    ctx: &CodecContext,
) -> Result<(), EncodeError> {
    write_message(writer, |encoder| {
        encoder.encode_one(models::signature_type::new(), &info.signature.ty())?;

        encoder.encode_one(
            models::environment::new(ctx.environments.count()),
            &info.environment,
        )?;

        encoder.encode_one(models::time::new(), &info.time)?;

        let subject_tokens = ctx.tokenizer.tokenize(&info.subject)?;

        encoder.encode_one(
            models::subject_length::new(&ctx.subject_length_cdf),
            &(subject_tokens.len() as u32),
        )?;

        encoder
            .with_model(models::subject::new(&ctx.token_cdf, subject_tokens.len()))
            .map_err(|_| EncodeError::ProgrammerError)?
            .encode_sequence(&subject_tokens)?;

        encoder
            .with_model(models::fixed_bytes::new(info.signature.len()))
            .map_err(|_| EncodeError::ProgrammerError)?
            .encode_sequence(info.signature.bytes())?;

        Ok(())
    })
}

pub fn decode_jwt_info(reader: &mut Base45ishDecoder, ctx: &CodecContext) -> JwtInfo {
    let bytes = reader.bytes();
    let mut decoder = Decoder::new(
        PRECISION,
        BitReader::endian(&bytes[..PAYLOAD_BYTES], LittleEndian),
    )
    .expect("valid token precision");

    let signature_type = decoder
        .decode_one(models::signature_type::new())
        .expect("slice input");
    let environment = decoder
        .decode_one(models::environment::new(ctx.environments.count()))
        .expect("slice input");
    let time = decoder
        .decode_one(models::time::new())
        .expect("slice input");
    let subject_length = decoder
        .decode_one(models::subject_length::new(&ctx.subject_length_cdf))
        .expect("slice input");

    let subject_tokens = decoder
        .with_model(models::subject::new(
            &ctx.token_cdf,
            subject_length as usize,
        ))
        .expect("token model fits the precision")
        .decode_sequence()
        .collect::<std::io::Result<Vec<_>>>()
        .expect("slice input");
    let subject = ctx.tokenizer.decode(&subject_tokens);

    let signature = decoder
        .with_model(models::fixed_bytes::new(signature_type.len()))
        .expect("token model fits the precision")
        .decode_sequence()
        .collect::<std::io::Result<Vec<_>>>()
        .expect("slice input");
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

pub fn encode_subject(
    writer: &mut Base45ishEncoder,
    subject: &str,
    ctx: &CodecContext,
) -> Result<(), EncodeError> {
    write_message(writer, |encoder| {
        let subject_tokens = ctx.tokenizer.tokenize(&subject)?;

        encoder.encode_one(
            models::subject_length::new(&ctx.subject_length_cdf),
            &(subject_tokens.len() as u32),
        )?;

        encoder
            .with_model(models::subject::new(&ctx.token_cdf, subject_tokens.len()))
            .map_err(|_| EncodeError::ProgrammerError)?
            .encode_sequence(&subject_tokens)?;

        Ok(())
    })
}

pub fn decode_subject(bitreader: &mut Base45ishDecoder, ctx: &CodecContext) -> String {
    let bytes = bitreader.bytes();
    let mut decoder = Decoder::new(
        PRECISION,
        BitReader::endian(&bytes[..PAYLOAD_BYTES], LittleEndian),
    )
    .expect("valid token precision");

    let subject_length = decoder
        .decode_one(models::subject_length::new(&ctx.subject_length_cdf))
        .expect("slice input");

    let subject_tokens = decoder
        .with_model(models::subject::new(
            &ctx.token_cdf,
            subject_length as usize,
        ))
        .expect("token model fits the precision")
        .decode_sequence()
        .collect::<std::io::Result<Vec<_>>>()
        .expect("slice input");

    ctx.tokenizer.decode(&subject_tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::EnvironmentInfos;
    #[test]
    fn rejects_legacy_tokens_before_arithmetic_decoding() {
        let ctx = CodecContext::with_static_data(EnvironmentInfos { infos: vec![] });
        assert!(matches!(
            crate::decompress_jwt(&ctx, "BCT$1"),
            Err(crate::DecompressError::UnknownVersion)
        ));
    }

    #[test]
    fn subject_round_trip_with_bundled_model() {
        let ctx = CodecContext::with_static_data(EnvironmentInfos { infos: vec![] });
        for i in 0..100 {
            let subject = format!("user{i}@example.com");
            let mut writer = Base45ishEncoder::new();
            encode_subject(&mut writer, &subject, &ctx).unwrap();
            let mut text = String::new();
            writer.finish(&mut text).unwrap();
            let mut reader = Base45ishDecoder::new(text.as_bytes()).unwrap();
            assert_eq!(decode_subject(&mut reader, &ctx), subject);
        }
    }
}
