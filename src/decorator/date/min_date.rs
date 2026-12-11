// Generated 1:1 module shell from class-validator-upstream/src/decorator/date/MinDate.ts
use crate::prelude::*;

pub const MIN_DATE: &str = "minDate";

pub fn minDate(value: &ValidationValue) -> bool {
    validate_named("minDate", value)
}

pub fn MinDate() -> ValidationDecorator {
    ValidationDecorator::named("MinDate")
}
