// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsBooleanString.ts
use crate::prelude::*;

pub const IS_BOOLEAN_STRING: &str = "isBooleanString";

pub fn isBooleanString(value: &ValidationValue) -> bool {
    validate_named("isBooleanString", value)
}

pub fn IsBooleanString() -> ValidationDecorator {
    ValidationDecorator::named("IsBooleanString")
}
