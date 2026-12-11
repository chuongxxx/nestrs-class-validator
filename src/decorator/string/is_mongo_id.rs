// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsMongoId.ts
use crate::prelude::*;

pub const IS_MONGO_ID: &str = "isMongoId";

pub fn isMongoId(value: &ValidationValue) -> bool {
    validate_named("isMongoId", value)
}

pub fn IsMongoId() -> ValidationDecorator {
    ValidationDecorator::named("IsMongoId")
}
