// Generated 1:1 module shell from class-validator-upstream/src/validation/ValidatorOptions.ts
use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ValidatorOptions {
    #[serde(flatten)]
    pub extra: JsonMap,
}
