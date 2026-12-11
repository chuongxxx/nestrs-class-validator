// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsCreditCard.ts
use crate::prelude::*;

pub const IS_CREDIT_CARD: &str = "isCreditCard";

pub fn isCreditCard(value: &ValidationValue) -> bool {
    validate_named("isCreditCard", value)
}

pub fn IsCreditCard() -> ValidationDecorator {
    ValidationDecorator::named("IsCreditCard")
}
