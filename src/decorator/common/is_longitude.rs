// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/IsLongitude.ts
use crate::prelude::*;

pub const IS_LONGITUDE: &str = "isLongitude";

pub fn isLongitude(value: &ValidationValue) -> bool {
    validate_named("isLongitude", value)
}

pub fn IsLongitude() -> ValidationDecorator {
    ValidationDecorator::named("IsLongitude")
}
