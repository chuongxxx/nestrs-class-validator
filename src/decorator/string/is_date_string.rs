// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsDateString.ts
use crate::prelude::*;

pub const IS_DATE_STRING: &str = "isDateString";

pub fn isDateString(value: &ValidationValue) -> bool {
    validate_named("isDateString", value)
}

pub fn IsDateString() -> ValidationDecorator {
    ValidationDecorator::named("IsDateString")
}
