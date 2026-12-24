#![doc = include_str!("../README.md")]

mod attrs;
mod builtins;
pub mod bundle;
mod cycles;
mod expansion;
pub mod lints;
mod lower;
mod program;
mod scope;

pub use sidex_diagnostics as diagnostics;
pub use sidex_ir as ir;

pub use crate::program::Bundle;
pub use crate::program::Program;
pub use crate::program::Schema;
