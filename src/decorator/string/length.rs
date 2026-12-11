// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/Length.ts
use crate::prelude::*;

pub const IS_LENGTH: &str = "isLength";

pub fn length(value: &ValidationValue) -> bool {
    validate_named("length", value)
}

pub fn Length() -> ValidationDecorator {
    ValidationDecorator::named("Length")
}
