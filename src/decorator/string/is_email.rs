// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsEmail.ts
use crate::prelude::*;

pub const IS_EMAIL: &str = "isEmail";

pub fn isEmail(value: &ValidationValue) -> bool {
    validate_named("isEmail", value)
}

pub fn IsEmail() -> ValidationDecorator {
    ValidationDecorator::named("IsEmail")
}
