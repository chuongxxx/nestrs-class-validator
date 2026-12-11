// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsVariableWidth.ts
use crate::prelude::*;

pub const IS_VARIABLE_WIDTH: &str = "isVariableWidth";

pub fn isVariableWidth(value: &ValidationValue) -> bool {
    validate_named("isVariableWidth", value)
}

pub fn IsVariableWidth() -> ValidationDecorator {
    ValidationDecorator::named("IsVariableWidth")
}
