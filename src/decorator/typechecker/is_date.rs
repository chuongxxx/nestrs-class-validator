// Generated 1:1 module shell from class-validator-upstream/src/decorator/typechecker/IsDate.ts
use crate::prelude::*;

pub const IS_DATE: &str = "isDate";

pub fn isDate(value: &ValidationValue) -> bool {
    validate_named("isDate", value)
}

pub fn IsDate() -> ValidationDecorator {
    ValidationDecorator::named("IsDate")
}
