// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsFQDN.ts
use crate::prelude::*;

pub const IS_FQDN: &str = "isFqdn";

pub fn isFQDN(value: &ValidationValue) -> bool {
    validate_named("isFQDN", value)
}

pub fn IsFQDN() -> ValidationDecorator {
    ValidationDecorator::named("IsFQDN")
}
