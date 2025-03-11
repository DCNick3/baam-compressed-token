use std::{array::TryFromSliceError, str::FromStr};

#[derive(Debug, thiserror::Error)]
#[error("Invalid signature type (`alg`)")]
pub struct SignatureTypeError;

/// The algorithms supported for signing/verifying JWTs
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Default, PartialEq, Eq, Hash, Copy, Clone)]
pub enum SignatureType {
    /// HMAC using SHA-256
    #[default]
    HS256,
    /// ECDSA using SHA-256
    ES256,
}

impl SignatureType {
    pub fn as_str(&self) -> &'static str {
        match self {
            SignatureType::HS256 => "HS256",
            SignatureType::ES256 => "ES256",
        }
    }

    pub fn len(&self) -> usize {
        match self {
            SignatureType::HS256 => 32,
            SignatureType::ES256 => 64,
        }
    }

    pub fn with_data(&self, data: &[u8]) -> Result<Signature, TryFromSliceError> {
        Ok(match self {
            SignatureType::HS256 => Signature::HS256(data.try_into()?),
            SignatureType::ES256 => Signature::ES256(data.try_into()?),
        })
    }
}

impl FromStr for SignatureType {
    type Err = SignatureTypeError;
    fn from_str(s: &str) -> Result<Self, SignatureTypeError> {
        match s {
            "HS256" => Ok(SignatureType::HS256),
            "ES256" => Ok(SignatureType::ES256),
            _ => Err(SignatureTypeError),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum Signature {
    HS256([u8; 32]),
    ES256([u8; 64]),
}

impl Signature {
    pub fn ty(&self) -> SignatureType {
        match self {
            Signature::HS256(_) => SignatureType::HS256,
            Signature::ES256(_) => SignatureType::ES256,
        }
    }

    pub fn bytes(&self) -> &[u8] {
        match self {
            Signature::HS256(bytes) => bytes,
            Signature::ES256(bytes) => bytes,
        }
    }

    pub fn len(&self) -> usize {
        self.ty().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_algorithm_enum_from_str() {
        assert!(SignatureType::from_str("HS256").is_ok());
        assert!(SignatureType::from_str("ES256").is_ok());
        assert!(SignatureType::from_str("HS384").is_err());
        assert!(SignatureType::from_str("HS512").is_err());
        assert!(SignatureType::from_str("RS256").is_err());
        assert!(SignatureType::from_str("RS384").is_err());
        assert!(SignatureType::from_str("RS512").is_err());
        assert!(SignatureType::from_str("PS256").is_err());
        assert!(SignatureType::from_str("PS384").is_err());
        assert!(SignatureType::from_str("PS512").is_err());
        assert!(SignatureType::from_str("").is_err());
    }
}
