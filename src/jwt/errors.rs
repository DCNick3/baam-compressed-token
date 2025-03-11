use std::{array::TryFromSliceError, num::ParseIntError};

use crate::jwt::{header::TokenTypeError, signature::SignatureTypeError};

#[derive(Debug, thiserror::Error)]
pub enum JwtParseError {
    #[error("Couldn't split the JWT token on dots")]
    Split,
    #[error("Signature length is incorrect")]
    InvalidSignatureLen(#[source] TryFromSliceError),

    #[error(transparent)]
    TokenType(#[from] TokenTypeError),
    #[error(transparent)]
    SignatureType(#[from] SignatureTypeError),

    #[error("Encountered an unexpected field")]
    UnexpectedField { expected: String, found: String },
    #[error("Expected EOF, but json was continuing")]
    ExpectedEof,

    #[error("Error parsing base64")]
    Base64(#[from] base64_simd::Error),
    #[error("Error parsing a number")]
    ParseNumber(#[from] ParseIntError),
    #[error("Error during parsing json")]
    Json(#[from] struson::reader::ReaderError),
}
