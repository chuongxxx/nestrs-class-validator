// Generated 1:1 module shell from class-validator-upstream/src/decorator/typechecker/IsNumber.ts
use crate::prelude::*;

pub const IS_NUMBER: &str = "isNumber";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct IsNumberOptions {
    #[serde(flatten)]
    pub extra: JsonMap,
}

pub fn isNumber(value: &ValidationValue) -> bool {
    validate_named("isNumber", value)
}

pub fn IsNumber() -> ValidationDecorator {
    ValidationDecorator::named("IsNumber")
}
