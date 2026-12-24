# Sidex: Runtime for Rust

[Sidex](https://oss.silitics.com/sidex/) is a data modeling language for cross-stack data exchange. This crate is the runtime of the Rust types that Sidex generates from schemas.

For example, `models/schemas/task.sidex` defines a record:

```sidex
record Task {
    title: string,
    completed: bool,
}
```

The build script generates the Rust type with [`sidex-build-rs`](https://crates.io/crates/sidex-build-rs), and the application reads and writes it as JSON:

```rust,ignore
use sidex::formats::json;

sidex::include_bundle!(tasks);

let task = json::from_str::<tasks::task::Task>(text)?;
println!("{}", json::to_string(&task)?);
```

See [Rust](https://oss.silitics.com/sidex/docs/generation/rust/) for the entire setup and the [API documentation](https://docs.rs/sidex/) for the concepts and features of the runtime.
