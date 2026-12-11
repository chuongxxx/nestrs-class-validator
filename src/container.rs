// Generated 1:1 module shell from class-validator-upstream/src/container.ts
use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UseContainerOptions {
    #[serde(flatten)]
    pub extra: JsonMap,
}

pub fn useContainer(value: &ValidationValue) -> bool {
    validate_named("useContainer", value)
}

pub fn getFromContainer(value: &ValidationValue) -> bool {
    validate_named("getFromContainer", value)
}
