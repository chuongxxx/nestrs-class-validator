// Generated 1:1 module shell from class-validator-upstream/src/decorator/typechecker/IsString.ts
use crate::prelude::*;

pub const IS_STRING: &str = "isString";

pub fn isString(value: &ValidationValue) -> bool {
    validate_named("isString", value)
}

pub fn IsString() -> ValidationDecorator {
    ValidationDecorator::named("IsString")
}
