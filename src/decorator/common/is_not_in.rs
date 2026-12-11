// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/IsNotIn.ts
use crate::prelude::*;

pub const IS_NOT_IN: &str = "isNotIn";

pub fn isNotIn(value: &ValidationValue) -> bool {
    validate_named("isNotIn", value)
}

pub fn IsNotIn() -> ValidationDecorator {
    ValidationDecorator::named("IsNotIn")
}
