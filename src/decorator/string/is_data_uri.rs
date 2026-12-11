// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsDataURI.ts
use crate::prelude::*;

pub const IS_DATA_URI: &str = "isDataURI";

pub fn isDataURI(value: &ValidationValue) -> bool {
    validate_named("isDataURI", value)
}

pub fn IsDataURI() -> ValidationDecorator {
    ValidationDecorator::named("IsDataURI")
}
