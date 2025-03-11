//! Based on `jsonwebtoken` crate. Modified to use `struson` for ordered json parsing, all crypto stripped.

use claims::JwtClaims;

use crate::{
    context::{EnvironmentInfo, EnvironmentInfos},
    jwt::{
        errors::JwtParseError,
        header::{Header, TokenType},
        signature::Signature,
    },
};

pub mod claims;
pub mod errors;
pub mod header;
mod json;
pub mod signature;

pub struct ParsedJwt {
    pub header: Header,
    pub claims: JwtClaims,
    pub signature: Signature,
}

impl ParsedJwt {
    pub fn parse(token: &str) -> Result<Self, JwtParseError> {
        let (message, signature) = token.rsplit_once('.').ok_or(JwtParseError::Split)?;
        let (header, payload) = message.rsplit_once('.').ok_or(JwtParseError::Split)?;
        let header = Header::parse(header.as_bytes())?;

        let signature_bytes = base64_simd::URL_SAFE_NO_PAD.decode_to_vec(signature)?;

        let signature = header
            .alg
            .with_data(&signature_bytes)
            .map_err(JwtParseError::InvalidSignatureLen)?;

        let claims = JwtClaims::parse(payload)?;

        Ok(Self {
            header,
            claims,
            signature,
        })
    }

    pub fn serialize(&self) -> String {
        let mut result = String::new();
        self.header.serialize_to(&mut result);
        result.push('.');
        self.claims.serialize_to(&mut result);
        result.push('.');

        base64_simd::URL_SAFE_NO_PAD.encode_append(self.signature.bytes(), &mut result);

        result
    }
}

/// Abbreviated Jwt info, dependent on the EnvironmentInfos
#[derive(Debug, Eq, PartialEq)]
pub struct JwtInfo {
    pub environment: u32,
    pub time: u64,
    pub subject: String,
    pub signature: Signature,
}

impl JwtInfo {
    pub fn from_jwt(environments: &EnvironmentInfos, jwt: ParsedJwt) -> Option<Self> {
        let ParsedJwt {
            header:
                Header {
                    typ: _,
                    alg: _,
                    kid,
                },
            claims: JwtClaims { aud, iss, exp, sub },
            signature,
        } = jwt;

        let environment = environments.find_matching(&kid, &iss, &aud)?;

        Some(Self {
            environment,
            time: exp,
            subject: sub,
            signature,
        })
    }

    pub fn into_jwt(self, environments: &EnvironmentInfos) -> ParsedJwt {
        let EnvironmentInfo {
            key_id,
            issuer,
            audience,
        } = environments.get(self.environment);

        ParsedJwt {
            header: Header {
                typ: TokenType::JWT,
                alg: self.signature.ty(),
                kid: key_id.to_string(),
            },
            claims: JwtClaims {
                aud: audience.to_string(),
                iss: issuer.to_string(),
                exp: self.time,
                sub: self.subject.clone(),
            },
            signature: self.signature,
        }
    }
}
