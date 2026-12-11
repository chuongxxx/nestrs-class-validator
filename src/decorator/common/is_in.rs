// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/IsIn.ts
use crate::prelude::*;

pub const IS_IN: &str = "isIn";

pub fn isIn(value: &ValidationValue) -> bool {
    validate_named("isIn", value)
}

pub fn IsIn() -> ValidationDecorator {
    ValidationDecorator::named("IsIn")
}
