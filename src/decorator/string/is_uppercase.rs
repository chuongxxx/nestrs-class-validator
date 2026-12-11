// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsUppercase.ts
use crate::prelude::*;

pub const IS_UPPERCASE: &str = "isUppercase";

pub fn isUppercase(value: &ValidationValue) -> bool {
    validate_named("isUppercase", value)
}

pub fn IsUppercase() -> ValidationDecorator {
    ValidationDecorator::named("IsUppercase")
}
