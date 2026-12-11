// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsIP.ts
use crate::prelude::*;

pub const IS_IP: &str = "isIp";

pub type IsIpVersion = JsonValue;

pub fn isIP(value: &ValidationValue) -> bool {
    validate_named("isIP", value)
}

pub fn IsIP() -> ValidationDecorator {
    ValidationDecorator::named("IsIP")
}
