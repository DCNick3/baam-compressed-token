mod data;

use crate::nlp::Tokenizer;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct EnvironmentInfo {
    pub key_id: String,
    pub issuer: String,
    pub audience: String,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct EnvironmentInfos {
    pub infos: Vec<EnvironmentInfo>,
}

impl EnvironmentInfos {
    pub fn count(&self) -> u32 {
        self.infos.len() as u32
    }

    pub fn find_matching(&self, key_id: &str, issuer: &str, audience: &str) -> Option<u32> {
        self.infos
            .iter()
            .position(|e| e.key_id == key_id && e.issuer == issuer && e.audience == audience)
            .map(|v| v as u32)
    }

    pub fn get(&self, id: u32) -> &EnvironmentInfo {
        &self.infos[id as usize]
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct CodecContext {
    pub environments: EnvironmentInfos,
    pub tokenizer: Tokenizer,
    pub subject_length_cdf: &'static [u32],
    pub token_cdf: &'static [u32],
}

impl CodecContext {
    pub fn with_static_data(environments: EnvironmentInfos) -> Self {
        let tokenizer = Tokenizer::new(data::TOKENS);

        Self {
            environments,
            tokenizer,
            subject_length_cdf: data::LENGTH_CDF,
            token_cdf: data::TOKEN_CDF,
        }
    }
}
