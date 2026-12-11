// Generated 1:1 module shell from class-validator-upstream/src/decorator/common/ValidateBy.ts
use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ValidateByOptions {
    #[serde(flatten)]
    pub extra: JsonMap,
}

pub fn buildMessage(value: &ValidationValue) -> bool {
    validate_named("buildMessage", value)
}

pub fn ValidateBy() -> ValidationDecorator {
    ValidationDecorator::named("ValidateBy")
}
