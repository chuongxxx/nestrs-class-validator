// Generated 1:1 module shell from class-validator-upstream/src/validation/ValidationUtils.ts
use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ValidationUtils;

pub fn constraintToString(value: &ValidationValue) -> bool {
    validate_named("constraintToString", value)
}
