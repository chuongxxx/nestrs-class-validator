// Generated 1:1 module shell from class-validator-upstream/src/decorator/date/MaxDate.ts
use crate::prelude::*;

pub const MAX_DATE: &str = "maxDate";

pub fn maxDate(value: &ValidationValue) -> bool {
    validate_named("maxDate", value)
}

pub fn MaxDate() -> ValidationDecorator {
    ValidationDecorator::named("MaxDate")
}
