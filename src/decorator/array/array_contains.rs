// Generated 1:1 module shell from class-validator-upstream/src/decorator/array/ArrayContains.ts
use crate::prelude::*;

pub const ARRAY_CONTAINS: &str = "arrayContains";

pub fn arrayContains(value: &ValidationValue) -> bool {
    validate_named("arrayContains", value)
}

pub fn ArrayContains() -> ValidationDecorator {
    ValidationDecorator::named("ArrayContains")
}
