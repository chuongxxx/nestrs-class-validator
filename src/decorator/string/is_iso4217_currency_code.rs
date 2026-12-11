// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/is-iso4217-currency-code.ts
use crate::prelude::*;

pub const IS_ISO4217_CURRENCY_CODE: &str = "isISO4217CurrencyCode";

pub fn isISO4217CurrencyCode(value: &ValidationValue) -> bool {
    validate_named("isISO4217CurrencyCode", value)
}

pub fn IsISO4217CurrencyCode() -> ValidationDecorator {
    ValidationDecorator::named("IsISO4217CurrencyCode")
}
