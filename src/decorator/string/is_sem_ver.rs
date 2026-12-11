// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsSemVer.ts
use crate::prelude::*;

pub const IS_SEM_VER: &str = "isSemVer";

pub fn isSemVer(value: &ValidationValue) -> bool {
    validate_named("isSemVer", value)
}

pub fn IsSemVer() -> ValidationDecorator {
    ValidationDecorator::named("IsSemVer")
}
