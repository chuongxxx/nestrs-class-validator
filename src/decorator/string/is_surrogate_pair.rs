// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsSurrogatePair.ts
use crate::prelude::*;

pub const IS_SURROGATE_PAIR: &str = "isSurrogatePair";

pub fn isSurrogatePair(value: &ValidationValue) -> bool {
    validate_named("isSurrogatePair", value)
}

pub fn IsSurrogatePair() -> ValidationDecorator {
    ValidationDecorator::named("IsSurrogatePair")
}
