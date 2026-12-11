// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsTimeZone.ts
use crate::prelude::*;

pub const IS_TIMEZONE: &str = "isTimeZone";

pub fn isTimeZone(value: &ValidationValue) -> bool {
    validate_named("isTimeZone", value)
}

pub fn IsTimeZone() -> ValidationDecorator {
    ValidationDecorator::named("IsTimeZone")
}
