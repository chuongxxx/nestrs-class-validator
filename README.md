# nestrs-class-validator

Rust port of `@nestjs/class-validator` from `class-validator-upstream`.

This crate keeps a 1:1 source module map under `src/` so upstream files,
decorators, and helper predicates remain traceable while Rust code can replace
the npm `validator` and `libphonenumber-js` dependencies with established Rust
validation primitives where available.

## DTO derive

Rust does not support TypeScript-style property decorators directly, so this
port exposes a derive macro that attaches validation rules to fields:

```rust
use class_validator::Validate;
use serde::Serialize;

#[derive(Serialize, Validate)]
struct CreateUserDto {
    #[validate(IsEmail, IsString)]
    email: String,
    #[validate(IsUUID)]
    id: String,
}
```

The derive is implemented by the sibling `class-validator-macros` proc-macro
crate, re-exported from `class_validator`, and returns field-level validation
errors.
