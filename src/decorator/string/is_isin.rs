// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsISIN.ts
use crate::prelude::*;

pub const IS_ISIN: &str = "isIsin";

pub fn isISIN(value: &ValidationValue) -> bool {
    validate_named("isISIN", value)
}

pub fn IsISIN() -> ValidationDecorator {
    ValidationDecorator::named("IsISIN")
}
