// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsAlpha.ts
use crate::prelude::*;

pub const IS_ALPHA: &str = "isAlpha";

pub fn isAlpha(value: &ValidationValue) -> bool {
    validate_named("isAlpha", value)
}

pub fn IsAlpha() -> ValidationDecorator {
    ValidationDecorator::named("IsAlpha")
}
