# Port Map

Baseline: `class-validator-upstream/src` from `@nestjs/class-validator` 0.14.0.

The Rust crate mirrors the upstream folder structure with snake_case filenames:

- `src/decorator/**` -> `class-validator/src/decorator/**`
- `src/metadata/**` -> `class-validator/src/metadata/**`
- `src/validation/**` -> `class-validator/src/validation/**`
- `src/validation-schema/**` -> `class-validator/src/validation_schema/**`
- `src/utils/**` -> `class-validator/src/utils/**`
- `src/container.ts`, `src/index.ts`, `src/register-decorator.ts` -> root Rust modules

Decorator constructors keep their upstream PascalCase names. Predicate helpers
keep their upstream camelCase names.

The sibling `class-validator-macros` crate provides the Rust-side decorator equivalent:
`#[derive(Validate)]` plus field-level `#[validate(IsEmail, IsString)]`
attributes.
