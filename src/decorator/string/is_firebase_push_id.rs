// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsFirebasePushId.ts
use crate::prelude::*;

pub const IS_FIREBASE_PUSH_ID: &str = "IsFirebasePushId";

pub fn isFirebasePushId(value: &ValidationValue) -> bool {
    validate_named("isFirebasePushId", value)
}

pub fn IsFirebasePushId() -> ValidationDecorator {
    ValidationDecorator::named("IsFirebasePushId")
}
