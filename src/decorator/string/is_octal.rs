// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsOctal.ts
use crate::prelude::*;

pub const IS_OCTAL: &str = "isOctal";

pub fn isOctal(value: &ValidationValue) -> bool {
    validate_named("isOctal", value)
}

pub fn IsOctal() -> ValidationDecorator {
    ValidationDecorator::named("IsOctal")
}
