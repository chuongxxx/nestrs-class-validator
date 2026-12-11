// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/NotContains.ts
use crate::prelude::*;

pub const NOT_CONTAINS: &str = "notContains";

pub fn notContains(value: &ValidationValue) -> bool {
    validate_named("notContains", value)
}

pub fn NotContains() -> ValidationDecorator {
    ValidationDecorator::named("NotContains")
}
