// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsISO31661Alpha3.ts
use crate::prelude::*;

pub const IS_ISO31661_ALPHA_3: &str = "isISO31661Alpha3";

pub fn isISO31661Alpha3(value: &ValidationValue) -> bool {
    validate_named("isISO31661Alpha3", value)
}

pub fn IsISO31661Alpha3() -> ValidationDecorator {
    ValidationDecorator::named("IsISO31661Alpha3")
}
