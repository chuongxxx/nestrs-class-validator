// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsISSN.ts
use crate::prelude::*;

pub const IS_ISSN: &str = "isISSN";

pub fn isISSN(value: &ValidationValue) -> bool {
    validate_named("isISSN", value)
}

pub fn IsISSN() -> ValidationDecorator {
    ValidationDecorator::named("IsISSN")
}
