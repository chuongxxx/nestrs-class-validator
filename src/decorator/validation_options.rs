// Generated 1:1 module shell from class-validator-upstream/src/decorator/ValidationOptions.ts
use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ValidationOptions {
    #[serde(flatten)]
    pub extra: JsonMap,
}

pub fn isValidationOptions(value: &ValidationValue) -> bool {
    validate_named("isValidationOptions", value)
}
