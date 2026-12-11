// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsHSL.ts
use crate::prelude::*;

pub const IS_HSL: &str = "isHSL";

pub fn isHSL(value: &ValidationValue) -> bool {
    validate_named("isHSL", value)
}

pub fn IsHSL() -> ValidationDecorator {
    ValidationDecorator::named("IsHSL")
}
