//! Plugins contributing to the generated modules.
//!
//! A [`Plugin`] contributes code at the level of bundles, schemas, and
//! definitions. The manifest activates the built-in plugins by name, for which
//! [`get`] is the registry.

pub mod types;
pub mod validate;

use std::sync::Arc;

use sidex_codegen::Code;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::context::BundleCtx;
use crate::context::SchemaCtx;

/// A contributor of generated code.
pub trait Plugin {
    /// Generates code for the `index.ts` of a bundle.
    #[expect(unused_variables, reason = "the default generates nothing")]
    fn visit_bundle(&self, ctx: &BundleCtx) -> Result<Code> {
        Ok(Code::new())
    }

    /// Generates code for the beginning of a schema's module.
    #[expect(unused_variables, reason = "the default generates nothing")]
    fn visit_schema(&self, ctx: &SchemaCtx) -> Result<Code> {
        Ok(Code::new())
    }

    /// Generates items for a definition.
    fn visit_def(&self, ctx: &SchemaCtx, def: &ir::Def) -> Result<Code>;

    /// Generates members of the object literal that accompanies the type of a
    /// definition.
    #[expect(unused_variables, reason = "the default generates nothing")]
    fn visit_def_value(&self, ctx: &SchemaCtx, def: &ir::Def) -> Result<Code> {
        Ok(Code::new())
    }
}

/// The built-in plugin called `name`.
pub fn get(name: &str) -> Option<Arc<dyn Plugin + Sync>> {
    match name {
        "types" => Some(Arc::new(types::Types)),
        "validate" => Some(Arc::new(validate::Validate)),
        _ => None,
    }
}
