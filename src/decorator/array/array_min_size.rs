// Generated 1:1 module shell from class-validator-upstream/src/decorator/array/ArrayMinSize.ts
use crate::prelude::*;

pub const ARRAY_MIN_SIZE: &str = "arrayMinSize";

pub fn arrayMinSize(value: &ValidationValue) -> bool {
    validate_named("arrayMinSize", value)
}

pub fn ArrayMinSize() -> ValidationDecorator {
    ValidationDecorator::named("ArrayMinSize")
}
