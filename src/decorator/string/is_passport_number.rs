// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsPassportNumber.ts
use crate::prelude::*;

pub const IS_PASSPORT_NUMBER: &str = "isPassportNumber";

pub fn isPassportNumber(value: &ValidationValue) -> bool {
    validate_named("isPassportNumber", value)
}

pub fn IsPassportNumber() -> ValidationDecorator {
    ValidationDecorator::named("IsPassportNumber")
}
