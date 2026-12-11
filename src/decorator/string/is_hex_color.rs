// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsHexColor.ts
use crate::prelude::*;

pub const IS_HEX_COLOR: &str = "isHexColor";

pub fn isHexColor(value: &ValidationValue) -> bool {
    validate_named("isHexColor", value)
}

pub fn IsHexColor() -> ValidationDecorator {
    ValidationDecorator::named("IsHexColor")
}
