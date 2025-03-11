use std::{convert::Infallible, ops::Range};

pub struct EnvironmentModelImpl {
    environment_count: u32,
}

impl arithmetic_coding_core::one_shot::Model for EnvironmentModelImpl {
    type Symbol = u32;
    type ValueError = Infallible;
    type B = u64;

    fn probability(&self, &env_id: &Self::Symbol) -> Result<Range<Self::B>, Self::ValueError> {
        Ok(env_id as u64..env_id as u64 + 1)
    }

    fn max_denominator(&self) -> Self::B {
        self.environment_count as u64
    }

    fn symbol(&self, value: Self::B) -> Self::Symbol {
        value as u32
    }
}

pub type EnvironmentModel = arithmetic_coding_core::one_shot::Wrapper<EnvironmentModelImpl>;

pub fn new(environment_count: u32) -> EnvironmentModel {
    EnvironmentModel::new(EnvironmentModelImpl { environment_count })
}
