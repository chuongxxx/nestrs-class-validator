// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsHalfWidth.ts
use crate::prelude::*;

pub const IS_HALF_WIDTH: &str = "isHalfWidth";

pub fn isHalfWidth(value: &ValidationValue) -> bool {
    validate_named("isHalfWidth", value)
}

pub fn IsHalfWidth() -> ValidationDecorator {
    ValidationDecorator::named("IsHalfWidth")
}
