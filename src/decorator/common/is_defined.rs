// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/IsDefined.ts
use crate::prelude::*;

pub const IS_DEFINED: &str = "is_defined";

pub fn isDefined(value: &ValidationValue) -> bool {
    validate_named("isDefined", value)
}

pub fn IsDefined() -> ValidationDecorator {
    ValidationDecorator::named("IsDefined")
}
