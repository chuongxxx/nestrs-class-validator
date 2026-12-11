// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsBIC.ts
use crate::prelude::*;

pub const IS_BIC: &str = "isBIC";

pub fn isBIC(value: &ValidationValue) -> bool {
    validate_named("isBIC", value)
}

pub fn IsBIC() -> ValidationDecorator {
    ValidationDecorator::named("IsBIC")
}
