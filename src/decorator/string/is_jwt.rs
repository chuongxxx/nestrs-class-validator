// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsJWT.ts
use crate::prelude::*;

pub const IS_JWT: &str = "isJwt";

pub fn isJWT(value: &ValidationValue) -> bool {
    validate_named("isJWT", value)
}

pub fn IsJWT() -> ValidationDecorator {
    ValidationDecorator::named("IsJWT")
}
