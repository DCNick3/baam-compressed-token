use std::ops::Range;

pub struct TimeModelImpl;

/// 1 Jan 2025
const EPOCH_START: u64 = 1735689600;
/// 1 Jan 2075
const EPOCH_END: u64 = 3313515600;

#[derive(Debug, thiserror::Error)]
#[error("Timestamp out of supported range")]
pub struct OutOfRangeError;

impl arithmetic_coding_core::one_shot::Model for TimeModelImpl {
    type Symbol = u64;
    type ValueError = OutOfRangeError;
    type B = u64;

    fn probability(&self, &time: &Self::Symbol) -> Result<Range<Self::B>, Self::ValueError> {
        match time {
            0..EPOCH_START | EPOCH_END.. => Err(OutOfRangeError),
            val => {
                let val = val - EPOCH_START;

                Ok(val..val + 1)
            }
        }
    }

    fn max_denominator(&self) -> Self::B {
        EPOCH_END - EPOCH_START
    }

    fn symbol(&self, value: Self::B) -> Self::Symbol {
        EPOCH_START + value
    }
}

pub type TimeModel = arithmetic_coding_core::one_shot::Wrapper<TimeModelImpl>;

pub fn new() -> TimeModel {
    TimeModel::new(TimeModelImpl)
}
