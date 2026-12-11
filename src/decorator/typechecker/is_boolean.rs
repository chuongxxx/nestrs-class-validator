// Generated 1:1 module shell from class-validator-upstream/src/decorator/typechecker/IsBoolean.ts
use crate::prelude::*;

pub const IS_BOOLEAN: &str = "isBoolean";

pub fn isBoolean(value: &ValidationValue) -> bool {
    validate_named("isBoolean", value)
}

pub fn IsBoolean() -> ValidationDecorator {
    ValidationDecorator::named("IsBoolean")
}
