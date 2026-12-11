// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsMultibyte.ts
use crate::prelude::*;

pub const IS_MULTIBYTE: &str = "isMultibyte";

pub fn isMultibyte(value: &ValidationValue) -> bool {
    validate_named("isMultibyte", value)
}

pub fn IsMultibyte() -> ValidationDecorator {
    ValidationDecorator::named("IsMultibyte")
}
