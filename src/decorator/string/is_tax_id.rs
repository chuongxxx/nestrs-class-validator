// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/is-tax-id.ts
use crate::prelude::*;

pub const IS_TAX_ID: &str = "isTaxId";

pub fn isTaxId(value: &ValidationValue) -> bool {
    validate_named("isTaxId", value)
}

pub fn IsTaxId() -> ValidationDecorator {
    ValidationDecorator::named("IsTaxId")
}
