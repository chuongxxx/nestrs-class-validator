// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/MinLength.ts
use crate::prelude::*;

pub const MIN_LENGTH: &str = "minLength";

pub fn minLength(value: &ValidationValue) -> bool {
    validate_named("minLength", value)
}

pub fn MinLength() -> ValidationDecorator {
    ValidationDecorator::named("MinLength")
}
