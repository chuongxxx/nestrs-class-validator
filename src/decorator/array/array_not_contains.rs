// Generated 1:1 module shell from class-validator-upstream/src/decorator/array/ArrayNotContains.ts
use crate::prelude::*;

pub const ARRAY_NOT_CONTAINS: &str = "arrayNotContains";

pub fn arrayNotContains(value: &ValidationValue) -> bool {
    validate_named("arrayNotContains", value)
}

pub fn ArrayNotContains() -> ValidationDecorator {
    ValidationDecorator::named("ArrayNotContains")
}
