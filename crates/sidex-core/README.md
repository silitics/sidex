# Sidex Core

This crate is the compiler of Sidex. It loads bundles and lowers them to the _intermediate representation_ (IR), which code generators consume. Sidex is a format- and language-agnostic data modeling and API definition framework with a focus on simplicity, extensibility, and developer ergonomics. To learn more, check out [Sidex's website](https://oss.silitics.com/sidex/).

⚠️ **Warning:** This crate is primarily for internal purposes and may see frequent breaking changes. If you want to write a code generator for Sidex, please instead use [`sidex-gen`](https://crates.io/crates/sidex-gen) which re-exports more stable functionality. 

## Compilation

```plain
┌───────────┐  parse  ┌──────────────┐  resolve and lower  ┌────┐
│ Schemas   │ ──────► │ Syntax Trees │ ──────────────────► │ IR │
└───────────┘         └──────────────┘                     └────┘
```

1. `Program::load_bundle` reads a bundle and its dependencies from the filesystem. The crate `sidex-syntax` parses the schemas.
2. `Program::compile` resolves the names in imports, types, and attributes to definitions. It parses attributes according to the attribute schemas of the plugins and checks the JSON representation of all types.

Errors in schemas are reported as diagnostics. Compilation continues after an error, so that a single run reports as many as possible.
