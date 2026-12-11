// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/IsLatLong.ts
use crate::prelude::*;

pub const IS_LATLONG: &str = "isLatLong";

pub fn isLatLong(value: &ValidationValue) -> bool {
    validate_named("isLatLong", value)
}

pub fn IsLatLong() -> ValidationDecorator {
    ValidationDecorator::named("IsLatLong")
}
