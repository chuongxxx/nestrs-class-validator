// Generated 1:1 module shell from class-validator-upstream/src/register-decorator.ts
use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ValidationDecoratorOptions {
    #[serde(flatten)]
    pub extra: JsonMap,
}

pub fn registerDecorator(value: &ValidationValue) -> bool {
    validate_named("registerDecorator", value)
}
