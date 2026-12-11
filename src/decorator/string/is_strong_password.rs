// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsStrongPassword.ts
use crate::prelude::*;

pub const IS_STRONG_PASSWORD: &str = "isStrongPassword";

pub type IsStrongPasswordOptions = JsonValue;

pub fn isStrongPassword(value: &ValidationValue) -> bool {
    validate_named("isStrongPassword", value)
}

pub fn IsStrongPassword() -> ValidationDecorator {
    ValidationDecorator::named("IsStrongPassword")
}
