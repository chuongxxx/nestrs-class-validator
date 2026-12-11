// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsBase58.ts
use crate::prelude::*;

pub const IS_BASE58: &str = "isBase58";

pub fn isBase58(value: &ValidationValue) -> bool {
    validate_named("isBase58", value)
}

pub fn IsBase58() -> ValidationDecorator {
    ValidationDecorator::named("IsBase58")
}
