use crate::jwt::{
    errors::JwtParseError,
    json::{JwtObjectStreamReader, JwtObjectStreamWriter},
};

pub struct JwtClaims {
    pub aud: String,
    pub iss: String,
    pub exp: u64,
    // pub iat: u64,
    // pub nbf: u64,
    pub sub: String,
}

impl JwtClaims {
    pub fn parse(base64_payload: &str) -> Result<Self, JwtParseError> {
        let json_payload = base64_simd::URL_SAFE_NO_PAD.decode_to_vec(base64_payload)?;

        // claims order:
        // "aud" : "baam.tatar/dev/login",
        // "iss" : "baam.tatar/dev",
        // "exp" : 1741613713,
        // "sub" : "..."
        // this order is arbitrarily chosen, as it's currently emitted by C#'s JsonWebTokenHandler

        let mut r = JwtObjectStreamReader::new(&json_payload)?;

        let aud = r.string("aud")?;
        let iss = r.string("iss")?;
        let exp = r.number("exp")?;
        // let iat = r.number("iat")?;
        // let nbf = r.number("nbf")?;

        let sub = r.string("sub")?;

        r.finish()?;

        Ok(Self {
            aud,
            iss,
            exp,
            // iat,
            // nbf,
            sub,
        })
    }

    pub fn serialize_to(&self, target: &mut String) {
        let mut buffer = Vec::new();
        let mut writer = JwtObjectStreamWriter::new(&mut buffer);

        writer.string("aud", &self.aud);
        writer.string("iss", &self.iss);
        writer.number("exp", self.exp);
        writer.string("sub", &self.sub);

        writer.finish();

        base64_simd::URL_SAFE_NO_PAD.encode_append(buffer, target)
    }
}
