// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsLowercase.ts
use crate::prelude::*;

pub const IS_LOWERCASE: &str = "isLowercase";

pub fn isLowercase(value: &ValidationValue) -> bool {
    validate_named("isLowercase", value)
}

pub fn IsLowercase() -> ValidationDecorator {
    ValidationDecorator::named("IsLowercase")
}
