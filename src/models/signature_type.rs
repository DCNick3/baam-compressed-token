use std::{convert::Infallible, ops::Range};

use crate::jwt::signature::SignatureType;

pub struct SignatureTypeModelImpl;

impl arithmetic_coding_core::one_shot::Model for SignatureTypeModelImpl {
    type Symbol = SignatureType;
    type ValueError = Infallible;
    type B = u64;

    fn probability(&self, &ty: &Self::Symbol) -> Result<Range<Self::B>, Self::ValueError> {
        Ok(match ty {
            SignatureType::HS256 => 0..1,
            SignatureType::ES256 => 1..2,
        })
    }

    fn max_denominator(&self) -> Self::B {
        2
    }

    fn symbol(&self, value: Self::B) -> Self::Symbol {
        match value {
            0 => SignatureType::HS256,
            1 => SignatureType::ES256,
            _ => unreachable!(),
        }
    }
}

pub type SignatureTypeModel = arithmetic_coding_core::one_shot::Wrapper<SignatureTypeModelImpl>;

pub fn new() -> SignatureTypeModel {
    SignatureTypeModel::new(SignatureTypeModelImpl)
}
