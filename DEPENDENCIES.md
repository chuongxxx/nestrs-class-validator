# Dependencies

Upstream `@nestjs/class-validator` depends on:

- `validator`
- `libphonenumber-js`
- TypeScript reflection/decorator runtime behavior

Rust replacements used here:

- `validator`: common validation functions and trait support.
- `url`: URL parsing and validation.
- `uuid`: UUID parsing and validation.
- `regex`: local fallback checks for string formats.
- `chrono`: date/time parsing support.
- `serde` / `serde_json`: runtime value model for schema-like validation.
- `once_cell`: global metadata/container storage helpers.

`libphonenumber-js` does not have a perfect 1:1 Rust replacement in this crate
yet, so phone/passport/tax-id style checks are routed through local fallback
validators until a more complete dependency is selected.
