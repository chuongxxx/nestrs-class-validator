// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsISBN.ts
use crate::prelude::*;

pub const IS_ISBN: &str = "isIsbn";

pub type IsISBNVersion = JsonValue;

pub fn isISBN(value: &ValidationValue) -> bool {
    validate_named("isISBN", value)
}

pub fn IsISBN() -> ValidationDecorator {
    ValidationDecorator::named("IsISBN")
}
