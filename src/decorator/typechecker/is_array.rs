// Generated 1:1 module shell from class-validator-upstream/src/decorator/typechecker/IsArray.ts
use crate::prelude::*;

pub const IS_ARRAY: &str = "isArray";

pub fn isArray(value: &ValidationValue) -> bool {
    validate_named("isArray", value)
}

pub fn IsArray() -> ValidationDecorator {
    ValidationDecorator::named("IsArray")
}
