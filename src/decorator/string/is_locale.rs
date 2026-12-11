// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsLocale.ts
use crate::prelude::*;

pub const IS_LOCALE: &str = "isLocale";

pub fn isLocale(value: &ValidationValue) -> bool {
    validate_named("isLocale", value)
}

pub fn IsLocale() -> ValidationDecorator {
    ValidationDecorator::named("IsLocale")
}
