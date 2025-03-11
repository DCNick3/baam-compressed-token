//! Based on `arithmetic_coding` & using `arithmetic_coding_core`. Modified to have API that is nicer for constant model switching & use our concrete bit io types

mod common;
mod decoder;
mod encoder;

pub use self::{decoder::Decoder, encoder::Encoder};
