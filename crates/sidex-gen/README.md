# Sidex: Code Generation

This crate is part of [Sidex](https://oss.silitics.com/sidex/). It contains the interface between the Sidex compiler and code generators.

A code generator implements the trait `Generator`, which receives the intermediate representation of a bundle, an output directory, and the configuration from the bundle manifest.
