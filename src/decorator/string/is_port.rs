// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsPort.ts
use crate::prelude::*;

pub const IS_PORT: &str = "isPort";

pub fn isPort(value: &ValidationValue) -> bool {
    validate_named("isPort", value)
}

pub fn IsPort() -> ValidationDecorator {
    ValidationDecorator::named("IsPort")
}
