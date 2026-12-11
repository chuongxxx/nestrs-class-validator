// Generated 1:1 module shell from class-validator-upstream/src/decorator/object/IsInstance.ts
use crate::prelude::*;

pub const IS_INSTANCE: &str = "isInstance";

pub fn isInstance(value: &ValidationValue) -> bool {
    validate_named("isInstance", value)
}

pub fn IsInstance() -> ValidationDecorator {
    ValidationDecorator::named("IsInstance")
}
