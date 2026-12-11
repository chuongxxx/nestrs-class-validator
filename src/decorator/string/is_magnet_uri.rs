// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsMagnetURI.ts
use crate::prelude::*;

pub const IS_MAGNET_URI: &str = "isMagnetURI";

pub fn isMagnetURI(value: &ValidationValue) -> bool {
    validate_named("isMagnetURI", value)
}

pub fn IsMagnetURI() -> ValidationDecorator {
    ValidationDecorator::named("IsMagnetURI")
}
