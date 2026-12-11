// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsMacAddress.ts
use crate::prelude::*;

pub const IS_MAC_ADDRESS: &str = "isMacAddress";

pub fn isMACAddress(value: &ValidationValue) -> bool {
    validate_named("isMACAddress", value)
}

pub fn IsMACAddress() -> ValidationDecorator {
    ValidationDecorator::named("IsMACAddress")
}
