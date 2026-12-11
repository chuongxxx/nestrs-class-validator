// Generated 1:1 module shell from class-validator-upstream/src/decorator/typechecker/IsObject.ts
use crate::prelude::*;

pub const IS_OBJECT: &str = "isObject";

pub fn isObject(value: &ValidationValue) -> bool {
    validate_named("isObject", value)
}

pub fn IsObject() -> ValidationDecorator {
    ValidationDecorator::named("IsObject")
}
