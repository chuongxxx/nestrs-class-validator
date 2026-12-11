// Generated 1:1 module shell from class-validator-upstream/src/decorator/typechecker/IsEnum.ts
use crate::prelude::*;

pub const IS_ENUM: &str = "isEnum";

pub fn isEnum(value: &ValidationValue) -> bool {
    validate_named("isEnum", value)
}

pub fn IsEnum() -> ValidationDecorator {
    ValidationDecorator::named("IsEnum")
}
