// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsMimeType.ts
use crate::prelude::*;

pub const IS_MIME_TYPE: &str = "isMimeType";

pub fn isMimeType(value: &ValidationValue) -> bool {
    validate_named("isMimeType", value)
}

pub fn IsMimeType() -> ValidationDecorator {
    ValidationDecorator::named("IsMimeType")
}
