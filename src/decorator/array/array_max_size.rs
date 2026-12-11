// Generated 1:1 module shell from class-validator-upstream/src/decorator/array/ArrayMaxSize.ts
use crate::prelude::*;

pub const ARRAY_MAX_SIZE: &str = "arrayMaxSize";

pub fn arrayMaxSize(value: &ValidationValue) -> bool {
    validate_named("arrayMaxSize", value)
}

pub fn ArrayMaxSize() -> ValidationDecorator {
    ValidationDecorator::named("ArrayMaxSize")
}
