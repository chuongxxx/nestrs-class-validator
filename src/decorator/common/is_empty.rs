// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/IsEmpty.ts
use crate::prelude::*;

pub const IS_EMPTY: &str = "isEmpty";

pub fn isEmpty(value: &ValidationValue) -> bool {
    validate_named("isEmpty", value)
}

pub fn IsEmpty() -> ValidationDecorator {
    ValidationDecorator::named("IsEmpty")
}
