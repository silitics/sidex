//! Typed attributes of the Python generator.
//!
//! The attributes are defined in
//! [`lib/py/schemas/attrs.sidex`](https://github.com/silitics/sidex/blob/main/crates/sidex-core/lib/py/schemas/attrs.sidex).
//! The Python generator reads them with [`opaque_type_attrs`].

mod generated;

use sidex_diagnostics::Result;
use sidex_ir as ir;

pub use crate::generated::attrs::*;

/// Name of the plugin in the typed attributes of the IR.
const PLUGIN: &str = "py";

/// Reads the `#[py(...)]` attributes of the opaque type `def`.
pub fn opaque_type_attrs(def: &ir::Def) -> Result<OpaqueTypeAttrs> {
    let attrs = ir::decode_typed_attrs(&def.typed_attrs, PLUGIN)?;
    Ok(attrs.unwrap_or(OpaqueTypeAttrs { typ: None }))
}
