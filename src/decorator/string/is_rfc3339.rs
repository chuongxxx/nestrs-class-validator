// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsRFC3339.ts
use crate::prelude::*;

pub const IS_RFC_3339: &str = "isRFC3339";

pub fn isRFC3339(value: &ValidationValue) -> bool {
    validate_named("isRFC3339", value)
}

pub fn IsRFC3339() -> ValidationDecorator {
    ValidationDecorator::named("IsRFC3339")
}
