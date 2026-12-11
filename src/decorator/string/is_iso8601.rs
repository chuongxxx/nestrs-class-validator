// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsISO8601.ts
use crate::prelude::*;

pub const IS_ISO8601: &str = "isIso8601";

pub fn isISO8601(value: &ValidationValue) -> bool {
    validate_named("isISO8601", value)
}

pub fn IsISO8601() -> ValidationDecorator {
    ValidationDecorator::named("IsISO8601")
}
