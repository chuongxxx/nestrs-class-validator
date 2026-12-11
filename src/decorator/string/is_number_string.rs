// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsNumberString.ts
use crate::prelude::*;

pub const IS_NUMBER_STRING: &str = "isNumberString";

pub fn isNumberString(value: &ValidationValue) -> bool {
    validate_named("isNumberString", value)
}

pub fn IsNumberString() -> ValidationDecorator {
    ValidationDecorator::named("IsNumberString")
}
