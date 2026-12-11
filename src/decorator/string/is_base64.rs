// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsBase64.ts
use crate::prelude::*;

pub const IS_BASE64: &str = "isBase64";

pub fn isBase64(value: &ValidationValue) -> bool {
    validate_named("isBase64", value)
}

pub fn IsBase64() -> ValidationDecorator {
    ValidationDecorator::named("IsBase64")
}
