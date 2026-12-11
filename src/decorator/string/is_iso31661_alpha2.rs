// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsISO31661Alpha2.ts
use crate::prelude::*;

pub const IS_ISO31661_ALPHA_2: &str = "isISO31661Alpha2";

pub fn isISO31661Alpha2(value: &ValidationValue) -> bool {
    validate_named("isISO31661Alpha2", value)
}

pub fn IsISO31661Alpha2() -> ValidationDecorator {
    ValidationDecorator::named("IsISO31661Alpha2")
}
