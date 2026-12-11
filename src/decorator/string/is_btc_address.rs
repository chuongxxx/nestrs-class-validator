// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsBtcAddress.ts
use crate::prelude::*;

pub const IS_BTC_ADDRESS: &str = "isBtcAddress";

pub fn isBtcAddress(value: &ValidationValue) -> bool {
    validate_named("isBtcAddress", value)
}

pub fn IsBtcAddress() -> ValidationDecorator {
    ValidationDecorator::named("IsBtcAddress")
}
