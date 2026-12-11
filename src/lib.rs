//! Rust port of `@nestjs/class-validator`.
//!
//! Source baseline: `class-validator-upstream` package `@nestjs/class-validator` 0.14.0.

#![allow(non_snake_case, non_camel_case_types, dead_code, unused_imports)]

pub mod axum;
pub mod container;
pub mod decorator;
pub mod index;
pub mod metadata;
pub mod prelude;
pub mod register_decorator;
pub mod utils;
pub mod validation;
pub mod validation_schema;

pub use axum::ValidatedJson;
pub use class_validator_macros::Validate;
pub use prelude::*;
