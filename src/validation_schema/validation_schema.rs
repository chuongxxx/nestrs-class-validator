// Generated 1:1 module shell from class-validator-upstream/src/validation-schema/ValidationSchema.ts
use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ValidationSchema {
    #[serde(flatten)]
    pub extra: JsonMap,
}
