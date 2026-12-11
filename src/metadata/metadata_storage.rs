// Generated 1:1 module shell from class-validator-upstream/src/metadata/MetadataStorage.ts
use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MetadataStorage;

pub fn getMetadataStorage(value: &ValidationValue) -> bool {
    validate_named("getMetadataStorage", value)
}
