// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsIBAN.ts
use crate::prelude::*;

pub const IS_IBAN: &str = "isIBAN";

pub fn isIBAN(value: &ValidationValue) -> bool {
    validate_named("isIBAN", value)
}

pub fn IsIBAN() -> ValidationDecorator {
    ValidationDecorator::named("IsIBAN")
}
