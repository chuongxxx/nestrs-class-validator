// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsUrl.ts
use crate::prelude::*;

pub const IS_URL: &str = "isUrl";

pub fn isURL(value: &ValidationValue) -> bool {
    validate_named("isURL", value)
}

pub fn IsUrl() -> ValidationDecorator {
    ValidationDecorator::named("IsUrl")
}
