// Generated 1:1 module shell from class-validator-upstream/src/decorator/number/Min.ts
use crate::prelude::*;

pub const MIN: &str = "min";

pub fn min(value: &ValidationValue) -> bool {
    validate_named("min", value)
}

pub fn Min() -> ValidationDecorator {
    ValidationDecorator::named("Min")
}
