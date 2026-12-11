// Generated 1:1 module shell from class-validator-upstream/src/decorator/string/IsEthereumAddress.ts
use crate::prelude::*;

pub const IS_ETHEREUM_ADDRESS: &str = "isEthereumAddress";

pub fn isEthereumAddress(value: &ValidationValue) -> bool {
    validate_named("isEthereumAddress", value)
}

pub fn IsEthereumAddress() -> ValidationDecorator {
    ValidationDecorator::named("IsEthereumAddress")
}
