// Generated 1:1 module shell from class-validator-upstream/src/decorator/object/IsNotEmptyObject.ts
use crate::prelude::*;

pub const IS_NOT_EMPTY_OBJECT: &str = "isNotEmptyObject";

pub fn isNotEmptyObject(value: &ValidationValue) -> bool {
    validate_named("isNotEmptyObject", value)
}

pub fn IsNotEmptyObject() -> ValidationDecorator {
    ValidationDecorator::named("IsNotEmptyObject")
}
