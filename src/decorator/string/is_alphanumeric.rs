// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsAlphanumeric.ts
use crate::prelude::*;

pub const IS_ALPHANUMERIC: &str = "isAlphanumeric";

pub fn isAlphanumeric(value: &ValidationValue) -> bool {
    validate_named("isAlphanumeric", value)
}

pub fn IsAlphanumeric() -> ValidationDecorator {
    ValidationDecorator::named("IsAlphanumeric")
}
