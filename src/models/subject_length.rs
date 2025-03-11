use std::ops::Range;

pub struct SubjectLengthModelImpl<'a> {
    cdf: &'a [u32],
}

#[derive(Debug, thiserror::Error)]
#[error("Subject length out of range")]
pub struct OutOfRangeError;

impl<'a> arithmetic_coding_core::one_shot::Model for SubjectLengthModelImpl<'a> {
    type Symbol = u32;
    type ValueError = OutOfRangeError;
    type B = u64;

    fn probability(&self, &length: &Self::Symbol) -> Result<Range<Self::B>, Self::ValueError> {
        if length as usize >= self.cdf.len() {
            return Err(OutOfRangeError);
        }

        let max = self.cdf[length as usize];
        let min = if length == 0 {
            0
        } else {
            self.cdf[length as usize - 1]
        };

        Ok(min as u64..max as u64)
    }

    fn max_denominator(&self) -> Self::B {
        *self.cdf.last().unwrap() as u64
    }

    fn symbol(&self, value: Self::B) -> Self::Symbol {
        match self.cdf.binary_search(&(value as u32)) {
            Ok(r) => r as u32 + 1,
            Err(r) => r as u32,
        }
    }
}

pub type SubjectLengthModel<'a> =
    arithmetic_coding_core::one_shot::Wrapper<SubjectLengthModelImpl<'a>>;

pub fn new(cdf: &[u32]) -> SubjectLengthModel {
    SubjectLengthModel::new(SubjectLengthModelImpl { cdf })
}
