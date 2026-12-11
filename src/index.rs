// Generated 1:1 module shell from class-validator-upstream/src/index.ts
use crate::prelude::*;

pub fn validate(value: &ValidationValue) -> bool {
    validate_named("validate", value)
}

pub fn validateOrReject(value: &ValidationValue) -> bool {
    validate_named("validateOrReject", value)
}

pub fn validateSync(value: &ValidationValue) -> bool {
    validate_named("validateSync", value)
}

pub fn registerSchema(value: &ValidationValue) -> bool {
    validate_named("registerSchema", value)
}
