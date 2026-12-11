// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/NotEquals.ts
use crate::prelude::*;

pub const NOT_EQUALS: &str = "notEquals";

pub fn notEquals(value: &ValidationValue) -> bool {
    validate_named("notEquals", value)
}

pub fn NotEquals() -> ValidationDecorator {
    ValidationDecorator::named("NotEquals")
}
