// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsDecimal.ts
use crate::prelude::*;

pub const IS_DECIMAL: &str = "isDecimal";

pub fn isDecimal(value: &ValidationValue) -> bool {
    validate_named("isDecimal", value)
}

pub fn IsDecimal() -> ValidationDecorator {
    ValidationDecorator::named("IsDecimal")
}
