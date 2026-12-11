// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsHash.ts
use crate::prelude::*;

pub const IS_HASH: &str = "isHash";

pub fn isHash(value: &ValidationValue) -> bool {
    validate_named("isHash", value)
}

pub fn IsHash() -> ValidationDecorator {
    ValidationDecorator::named("IsHash")
}
