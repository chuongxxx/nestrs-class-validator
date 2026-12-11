// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/IsNotEmpty.ts
use crate::prelude::*;

pub const IS_NOT_EMPTY: &str = "isNotEmpty";

pub fn isNotEmpty(value: &ValidationValue) -> bool {
    validate_named("isNotEmpty", value)
}

pub fn IsNotEmpty() -> ValidationDecorator {
    ValidationDecorator::named("IsNotEmpty")
}
