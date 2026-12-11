// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsPhoneNumber.ts
use crate::prelude::*;

pub const IS_PHONE_NUMBER: &str = "isPhoneNumber";

pub fn isPhoneNumber(value: &ValidationValue) -> bool {
    validate_named("isPhoneNumber", value)
}

pub fn IsPhoneNumber() -> ValidationDecorator {
    ValidationDecorator::named("IsPhoneNumber")
}
