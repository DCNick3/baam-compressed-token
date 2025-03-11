use std::str::FromStr;

use crate::jwt::{
    errors::JwtParseError,
    json::{JwtObjectStreamReader, JwtObjectStreamWriter},
    signature::SignatureType,
};

#[derive(Debug, thiserror::Error)]
#[error("Invalid token type (`typ`) value")]
pub struct TokenTypeError;

#[derive(Debug, Default, PartialEq, Eq, Hash, Copy, Clone)]
pub enum TokenType {
    #[default]
    JWT,
}

impl TokenType {
    pub fn as_str(&self) -> &'static str {
        match self {
            TokenType::JWT => "JWT",
        }
    }
}

impl FromStr for TokenType {
    type Err = TokenTypeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "JWT" => Ok(Self::JWT),
            _ => Err(TokenTypeError),
        }
    }
}

/// A basic JWT header, the alg defaults to HS256 and typ is automatically
/// set to `JWT`. All the other fields are optional.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Header {
    /// The algorithm used
    ///
    /// Defined in [RFC7515#4.1.1](https://tools.ietf.org/html/rfc7515#section-4.1.1).
    pub alg: SignatureType,
    /// Key ID
    ///
    /// Defined in [RFC7515#4.1.4](https://tools.ietf.org/html/rfc7515#section-4.1.4).
    pub kid: String,
    /// The type of JWS: it can only be "JWT" here
    ///
    /// Defined in [RFC7515#4.1.9](https://tools.ietf.org/html/rfc7515#section-4.1.9).
    pub typ: TokenType,
}

impl Header {
    /// Converts an encoded part into the Header struct if possible
    pub fn parse(encoded_part: &[u8]) -> Result<Self, JwtParseError> {
        let json_payload = base64_simd::URL_SAFE_NO_PAD.decode_to_vec(encoded_part)?;

        let mut r = JwtObjectStreamReader::new(&json_payload)?;

        // this order is arbitrarily chosen as it's currently emitted by C#'s JsonWebTokenHandler

        let alg = r.string("alg")?.parse()?;
        let kid = r.string("kid")?;
        let typ = r.string("typ")?.parse()?;

        Ok(Self { alg, kid, typ })
    }

    pub fn serialize_to(&self, target: &mut String) {
        let mut buffer = Vec::new();
        let mut writer = JwtObjectStreamWriter::new(&mut buffer);

        writer.string("alg", self.alg.as_str());
        writer.string("kid", &self.kid);
        writer.string("typ", self.typ.as_str());
        writer.finish();

        base64_simd::URL_SAFE_NO_PAD.encode_append(buffer, target)
    }
}
