use crate::{
    base45ish::{Base45ishDecodeError, Base45ishDecoder, Base45ishEncodeError, Base45ishEncoder},
    context::CodecContext,
    encodings::EncodeError,
    jwt::errors::JwtParseError,
};

pub mod base45ish;

pub mod context;
pub mod encodings;
pub mod jwt;
mod models;
pub mod nlp;
#[cfg(test)]
mod tests;

#[cfg(feature = "capi")]
pub mod capi;
#[cfg(feature = "capi")]
pub use capi::*;

/// cbindgen:ignore
// The upstream interval arithmetic produces a distinct token format.
pub const VERSION: char = '2';
const PREFIX: &str = "BCT$";

#[derive(Debug, thiserror::Error)]
pub enum CompressError {
    #[error("Parsing JWT")]
    ParseJwt(#[from] JwtParseError),
    #[error("Could not find a matching environment")]
    MismatchedEnvironment,
    #[error("Error during token encoding")]
    Encoding(#[from] EncodeError),
    #[error("Error during base45ish encoding")]
    Base45ish(#[from] Base45ishEncodeError),
}

pub fn compress_jwt(context: &CodecContext, jwt: &str) -> Result<String, CompressError> {
    let jwt = jwt::ParsedJwt::parse(jwt)?;
    let jwt = jwt::JwtInfo::from_jwt(&context.environments, jwt)
        .ok_or(CompressError::MismatchedEnvironment)?;

    let mut writer = Base45ishEncoder::new();
    encodings::encode_jwt_info(&mut writer, &jwt, context)?;

    let mut output = PREFIX.to_string();
    output.push(VERSION);

    writer.finish(&mut output)?;

    Ok(output)
}

#[derive(Debug, thiserror::Error)]
pub enum DecompressError {
    #[error("The magic prefix is missing")]
    MissingPrefix,
    #[error("Unknown encoding version")]
    UnknownVersion,
    #[error("Error during base45ish decoding")]
    Base45ish(#[from] Base45ishDecodeError),
}

pub fn decompress_jwt(context: &CodecContext, compressed: &str) -> Result<String, DecompressError> {
    let compressed = compressed
        .strip_prefix(PREFIX)
        .ok_or(DecompressError::MissingPrefix)?;
    let mut compressed = compressed.chars();
    let version = compressed.next().ok_or(DecompressError::UnknownVersion)?;
    if version != VERSION {
        return Err(DecompressError::UnknownVersion);
    }
    let compressed = compressed.as_str();

    let mut reader = Base45ishDecoder::new(compressed.as_bytes())?;

    let jwt = encodings::decode_jwt_info(&mut reader, context);
    let jwt = jwt.into_jwt(&context.environments);

    Ok(jwt.serialize())
}
