// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsPostalCode.ts
use crate::prelude::*;

pub const IS_POSTAL_CODE: &str = "isPostalCode";

pub fn isPostalCode(value: &ValidationValue) -> bool {
    validate_named("isPostalCode", value)
}

pub fn IsPostalCode() -> ValidationDecorator {
    ValidationDecorator::named("IsPostalCode")
}
