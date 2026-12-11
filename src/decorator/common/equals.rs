// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/Equals.ts
use crate::prelude::*;

pub const EQUALS: &str = "equals";

pub fn equals(value: &ValidationValue) -> bool {
    validate_named("equals", value)
}

pub fn Equals() -> ValidationDecorator {
    ValidationDecorator::named("Equals")
}
