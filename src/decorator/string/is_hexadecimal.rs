// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsHexadecimal.ts
use crate::prelude::*;

pub const IS_HEXADECIMAL: &str = "isHexadecimal";

pub fn isHexadecimal(value: &ValidationValue) -> bool {
    validate_named("isHexadecimal", value)
}

pub fn IsHexadecimal() -> ValidationDecorator {
    ValidationDecorator::named("IsHexadecimal")
}
