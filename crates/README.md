# Sidex Crates

## Compiler

- [`sidex-syntax`](sidex-syntax): Lexer, parser, and syntax tree of schemas.
- [`sidex-core`](sidex-core): Loads bundles, resolves names, and lowers schemas to the intermediate representation. Contains the built-in types and attribute schemas.
- [`sidex-ir`](sidex-ir): Intermediate representation, generated from [`lib/meta`](../lib/meta).
- [`sidex-diagnostics`](sidex-diagnostics): Errors and warnings with source locations.
- [`sidex-fmt`](sidex-fmt): Formatter for schemas.
- [`sidex-cli`](sidex-cli): Command line tool `sidex`.
- [`sidex-build-rs`](sidex-build-rs): Generates Rust code in Cargo build scripts.

## Attributes

These crates give code generators typed access to the attributes of a plugin.

- [`sidex-attrs-api`](sidex-attrs-api): Stability, lifecycle, and groups.
- [`sidex-attrs-json`](sidex-attrs-json): JSON representation.
- [`sidex-attrs-py`](sidex-attrs-py): Python types.
- [`sidex-attrs-rust`](sidex-attrs-rust): Rust types, derives, and visibility.
- [`sidex-attrs-validate`](sidex-attrs-validate): Validation rules.
- [`sidex-validate-expr`](sidex-validate-expr): Parser for the expressions in validation rules.

## Code Generation

- [`sidex-gen`](sidex-gen): Interface of code generators.
- [`sidex-gen-ir`](sidex-gen-ir), [`sidex-gen-json-schema`](sidex-gen-json-schema), [`sidex-gen-py`](sidex-gen-py), [`sidex-gen-rs`](sidex-gen-rs), [`sidex-gen-rs-embedded`](sidex-gen-rs-embedded), [`sidex-gen-ts`](sidex-gen-ts): Code generators.
- [`sidex-codegen`](sidex-codegen), [`sidex-codegen-macros`](sidex-codegen-macros): Indentation-aware templates for Python and TypeScript.
- [`sidex-fuzz`](sidex-fuzz): Generates random JSON values of a type.

## Runtime

- [`sidex`](sidex): Runtime of generated Rust code.
- [`sidex-embedded`](sidex-embedded): Runtime of generated Rust code for targets without an allocator.
- [`sidex-types-json-schema`](sidex-types-json-schema), [`sidex-types-openapi`](sidex-types-openapi): Rust types for JSON Schema and OpenAPI.

## Tests

- [`sidex-testing`](sidex-testing): Helpers for testing the compiler and the code generators.
- [`sidex-serde-tests`](sidex-serde-tests), [`sidex-embedded-tests`](sidex-embedded-tests), [`sidex-validate-tests`](sidex-validate-tests): Tests of generated Rust code.
