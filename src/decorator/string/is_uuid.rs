// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsUUID.ts
use crate::prelude::*;

pub const IS_UUID: &str = "isUuid";

pub type UUIDVersion = JsonValue;

pub fn isUUID(value: &ValidationValue) -> bool {
    validate_named("isUUID", value)
}

pub fn IsUUID() -> ValidationDecorator {
    ValidationDecorator::named("IsUUID")
}
