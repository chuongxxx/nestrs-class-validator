// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsCurrency.ts
use crate::prelude::*;

pub const IS_CURRENCY: &str = "isCurrency";

pub fn isCurrency(value: &ValidationValue) -> bool {
    validate_named("isCurrency", value)
}

pub fn IsCurrency() -> ValidationDecorator {
    ValidationDecorator::named("IsCurrency")
}
