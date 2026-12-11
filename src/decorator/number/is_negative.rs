// Generated 1:1 module shell from class-validator-upstream/src/decorator/number/IsNegative.ts
use crate::prelude::*;

pub const IS_NEGATIVE: &str = "isNegative";

pub fn isNegative(value: &ValidationValue) -> bool {
    validate_named("isNegative", value)
}

pub fn IsNegative() -> ValidationDecorator {
    ValidationDecorator::named("IsNegative")
}
