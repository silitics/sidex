# Sidex: Fuzz

This crate is part of [Sidex](https://oss.silitics.com/sidex/). It generates random JSON values of Sidex types. The values have the JSON representation that the `#[json(...)]` attributes of the types define.

The generator is deterministic. The same type and seed always produce the same value, so a test can report a seed instead of the value that made it fail.

The command `sidex json generate` uses this crate to generate test data and examples. Conformance tests check that the implementations for different languages read the same values.
