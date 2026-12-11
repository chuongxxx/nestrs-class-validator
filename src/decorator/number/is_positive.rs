// Generated 1:1 module shell from class-validator-upstream/src/decorator/number/IsPositive.ts
use crate::prelude::*;

pub const IS_POSITIVE: &str = "isPositive";

pub fn isPositive(value: &ValidationValue) -> bool {
    validate_named("isPositive", value)
}

pub fn IsPositive() -> ValidationDecorator {
    ValidationDecorator::named("IsPositive")
}
