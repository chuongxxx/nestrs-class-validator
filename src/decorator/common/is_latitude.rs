// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/IsLatitude.ts
use crate::prelude::*;

pub const IS_LATITUDE: &str = "isLatitude";

pub fn isLatitude(value: &ValidationValue) -> bool {
    validate_named("isLatitude", value)
}

pub fn IsLatitude() -> ValidationDecorator {
    ValidationDecorator::named("IsLatitude")
}
