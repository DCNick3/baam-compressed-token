use std::{convert::Infallible, ops::Range};

pub struct FixedBytesModelImpl {
    byte_count: usize,
}

impl arithmetic_coding_core::fixed_length::Model for FixedBytesModelImpl {
    type Symbol = u8;
    type ValueError = Infallible;
    type B = u64;

    fn probability(&self, &val: &Self::Symbol) -> Result<Range<Self::B>, Self::ValueError> {
        Ok(val as u64..val as u64 + 1)
    }

    fn max_denominator(&self) -> Self::B {
        1 << u8::BITS
    }

    fn symbol(&self, value: Self::B) -> Self::Symbol {
        value as u8
    }

    fn length(&self) -> usize {
        self.byte_count
    }
}

pub type FixedBytesModel = arithmetic_coding_core::fixed_length::Wrapper<FixedBytesModelImpl>;

pub fn new(byte_count: usize) -> FixedBytesModel {
    FixedBytesModel::new(FixedBytesModelImpl { byte_count })
}
