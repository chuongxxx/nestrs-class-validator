// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsIdentityCard.ts
use crate::prelude::*;

pub const IS_IDENTITY_CARD: &str = "isIdentityCard";

pub fn isIdentityCard(value: &ValidationValue) -> bool {
    validate_named("isIdentityCard", value)
}

pub fn IsIdentityCard() -> ValidationDecorator {
    ValidationDecorator::named("IsIdentityCard")
}
