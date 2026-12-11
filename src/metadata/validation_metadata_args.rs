// Generated 1:1 module shell from class-validator-upstream/src/metadata/ValidationMetadataArgs.ts
use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ValidationMetadataArgs {
    #[serde(flatten)]
    pub extra: JsonMap,
}
