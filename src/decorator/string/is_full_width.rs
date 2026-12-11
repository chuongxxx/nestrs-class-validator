// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsFullWidth.ts
use crate::prelude::*;

pub const IS_FULL_WIDTH: &str = "isFullWidth";

pub fn isFullWidth(value: &ValidationValue) -> bool {
    validate_named("isFullWidth", value)
}

pub fn IsFullWidth() -> ValidationDecorator {
    ValidationDecorator::named("IsFullWidth")
}
