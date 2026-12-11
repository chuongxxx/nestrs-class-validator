// Generated 1:1 module shell from class-validator-upstream/src/decorator/number/Max.ts
use crate::prelude::*;

pub const MAX: &str = "max";

pub fn max(value: &ValidationValue) -> bool {
    validate_named("max", value)
}

pub fn Max() -> ValidationDecorator {
    ValidationDecorator::named("Max")
}
