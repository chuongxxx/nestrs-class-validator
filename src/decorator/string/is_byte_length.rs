// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsByteLength.ts
use crate::prelude::*;

pub const IS_BYTE_LENGTH: &str = "isByteLength";

pub fn isByteLength(value: &ValidationValue) -> bool {
    validate_named("isByteLength", value)
}

pub fn IsByteLength() -> ValidationDecorator {
    ValidationDecorator::named("IsByteLength")
}
