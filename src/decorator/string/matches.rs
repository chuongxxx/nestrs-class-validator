// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/Matches.ts
use crate::prelude::*;

pub const MATCHES: &str = "matches";

pub fn matches(value: &ValidationValue) -> bool {
    validate_named("matches", value)
}

pub fn Matches() -> ValidationDecorator {
    ValidationDecorator::named("Matches")
}
