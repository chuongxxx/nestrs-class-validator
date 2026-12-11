// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsEAN.ts
use crate::prelude::*;

pub const IS_EAN: &str = "isEAN";

pub fn isEAN(value: &ValidationValue) -> bool {
    validate_named("isEAN", value)
}

pub fn IsEAN() -> ValidationDecorator {
    ValidationDecorator::named("IsEAN")
}
