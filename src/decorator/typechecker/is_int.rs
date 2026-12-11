// Generated 1:1 module shell from class-validator-upstream/src/decorator/typechecker/IsInt.ts
use crate::prelude::*;

pub const IS_INT: &str = "isInt";

pub fn isInt(value: &ValidationValue) -> bool {
    validate_named("isInt", value)
}

pub fn IsInt() -> ValidationDecorator {
    ValidationDecorator::named("IsInt")
}
