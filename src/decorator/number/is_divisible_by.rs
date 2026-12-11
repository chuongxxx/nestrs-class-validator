// Generated 1:1 module shell from class-validator-upstream/src/decorator/number/IsDivisibleBy.ts
use crate::prelude::*;

pub const IS_DIVISIBLE_BY: &str = "isDivisibleBy";

pub fn isDivisibleBy(value: &ValidationValue) -> bool {
    validate_named("isDivisibleBy", value)
}

pub fn IsDivisibleBy() -> ValidationDecorator {
    ValidationDecorator::named("IsDivisibleBy")
}
