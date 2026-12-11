// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/Contains.ts
use crate::prelude::*;

pub const CONTAINS: &str = "contains";

pub fn contains(value: &ValidationValue) -> bool {
    validate_named("contains", value)
}

pub fn Contains() -> ValidationDecorator {
    ValidationDecorator::named("Contains")
}
