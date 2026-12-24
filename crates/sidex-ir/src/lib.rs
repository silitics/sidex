#![doc = include_str!("../README.md")]
//!
//! The root structure of the Sidex IR is [`Ir`], a flat collection of
//! [`Bundle`]s, [`Schema`]s, [`Def`]s, and [`Source`]s. References between
//! entities are typed indexes ([`BundleIdx`], [`SchemaIdx`], [`DefIdx`]) and
//! cross-bundle references are [`DefRef`] triples. Indexing an [`Ir`] with any
//! of them yields the referenced entity.
//!
//! Code generators typically iterate [`Ir::schemas_of`] and [`Ir::defs_of`],
//! identify definitions with [`Ir::def_path`] and [`Ir::builtin`], and resolve
//! field types with [`Ir::resolve_aliases`] and [`Ir::record_type`].
//!
//! Note that the data structures in this crate are generated with Sidex itself
//! from [`lib/meta/schemas/ir.sidex`](https://github.com/silitics/sidex/blob/main/lib/meta/schemas/ir.sidex).

mod arena;
mod attrs;
mod builtin;
mod generated;
pub mod rename;
mod types;

use std::ops::Deref;

pub use crate::arena::DefPath;
pub use crate::attrs::TypedAttrs;
pub use crate::attrs::TypedAttrsError;
pub use crate::attrs::decode_typed_attrs;
pub use crate::builtin::Builtin;
pub use crate::generated::ir::*;

/// Index of the standard library bundle, which every IR contains.
pub const STD_BUNDLE_IDX: BundleIdx = BundleIdx(0);

impl Ident {
    /// Text of the identifier.
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl Docs {
    /// Markdown text of the documentation.
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl Deref for Docs {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}
