// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsJSON.ts
use crate::prelude::*;

pub const IS_JSON: &str = "isJson";

pub fn isJSON(value: &ValidationValue) -> bool {
    validate_named("isJSON", value)
}

pub fn IsJSON() -> ValidationDecorator {
    ValidationDecorator::named("IsJSON")
}
