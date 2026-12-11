// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsRgbColor.ts
use crate::prelude::*;

pub const IS_RGB_COLOR: &str = "isRgbColor";

pub fn isRgbColor(value: &ValidationValue) -> bool {
    validate_named("isRgbColor", value)
}

pub fn IsRgbColor() -> ValidationDecorator {
    ValidationDecorator::named("IsRgbColor")
}
