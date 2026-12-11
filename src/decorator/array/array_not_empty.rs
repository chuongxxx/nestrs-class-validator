// Generated 1:1 module shell from class-validator-upstream/src/decorator/array/ArrayNotEmpty.ts
use crate::prelude::*;

pub const ARRAY_NOT_EMPTY: &str = "arrayNotEmpty";

pub fn arrayNotEmpty(value: &ValidationValue) -> bool {
    validate_named("arrayNotEmpty", value)
}

pub fn ArrayNotEmpty() -> ValidationDecorator {
    ValidationDecorator::named("ArrayNotEmpty")
}
