// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsMilitaryTime.ts
use crate::prelude::*;

pub const IS_MILITARY_TIME: &str = "isMilitaryTime";

pub fn isMilitaryTime(value: &ValidationValue) -> bool {
    validate_named("isMilitaryTime", value)
}

pub fn IsMilitaryTime() -> ValidationDecorator {
    ValidationDecorator::named("IsMilitaryTime")
}
