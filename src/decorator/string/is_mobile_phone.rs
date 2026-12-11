// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsMobilePhone.ts
use crate::prelude::*;

pub const IS_MOBILE_PHONE: &str = "isMobilePhone";

pub fn isMobilePhone(value: &ValidationValue) -> bool {
    validate_named("isMobilePhone", value)
}

pub fn IsMobilePhone() -> ValidationDecorator {
    ValidationDecorator::named("IsMobilePhone")
}
