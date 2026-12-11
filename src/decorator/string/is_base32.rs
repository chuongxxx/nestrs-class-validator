// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsBase32.ts
use crate::prelude::*;

pub const IS_BASE32: &str = "isBase32";

pub fn isBase32(value: &ValidationValue) -> bool {
    validate_named("isBase32", value)
}

pub fn IsBase32() -> ValidationDecorator {
    ValidationDecorator::named("IsBase32")
}
