// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsAscii.ts
use crate::prelude::*;

pub const IS_ASCII: &str = "isAscii";

pub fn isAscii(value: &ValidationValue) -> bool {
    validate_named("isAscii", value)
}

pub fn IsAscii() -> ValidationDecorator {
    ValidationDecorator::named("IsAscii")
}
