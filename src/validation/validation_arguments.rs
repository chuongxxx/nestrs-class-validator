// Generated 1:1 module shell from class-validator-upstream/src/validation/ValidationArguments.ts
use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ValidationArguments {
    #[serde(flatten)]
    pub extra: JsonMap,
}
