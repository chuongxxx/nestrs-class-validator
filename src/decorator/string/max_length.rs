// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/MaxLength.ts
use crate::prelude::*;

pub const MAX_LENGTH: &str = "maxLength";

pub fn maxLength(value: &ValidationValue) -> bool {
    validate_named("maxLength", value)
}

pub fn MaxLength() -> ValidationDecorator {
    ValidationDecorator::named("MaxLength")
}
