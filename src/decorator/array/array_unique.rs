// Generated 1:1 module shell from class-validator-upstream/src/decorator/array/ArrayUnique.ts
use crate::prelude::*;

pub const ARRAY_UNIQUE: &str = "arrayUnique";

pub type ArrayUniqueIdentifier = JsonValue;

pub fn arrayUnique(value: &ValidationValue) -> bool {
    validate_named("arrayUnique", value)
}

pub fn ArrayUnique() -> ValidationDecorator {
    ValidationDecorator::named("ArrayUnique")
}
