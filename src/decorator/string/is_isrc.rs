// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsISRC.ts
use crate::prelude::*;

pub const IS_ISRC: &str = "isISRC";

pub fn isISRC(value: &ValidationValue) -> bool {
    validate_named("isISRC", value)
}

pub fn IsISRC() -> ValidationDecorator {
    ValidationDecorator::named("IsISRC")
}
