//! Plugins contributing to the generated modules.
//!
//! A [`Plugin`] contributes code at the level of bundles, schemas, and
//! definitions. The manifest activates the built-in plugins by name, for which
//! [`get`] is the registry.

pub mod builder;
pub mod schemars;
pub mod serde;
pub mod types;

use std::sync::Arc;

use proc_macro2::TokenStream;
use sidex_gen::diagnostics::Result;

use crate::context::BundleCtx;
use crate::context::SchemaCtx;
use crate::model::RsType;

/// A contributor of generated code.
pub trait Plugin {
    /// Generates code for the root of a bundle's module.
    #[expect(unused_variables, reason = "the default generates nothing")]
    fn visit_bundle(&self, ctx: &BundleCtx) -> Result<TokenStream> {
        Ok(TokenStream::new())
    }

    /// Generates code for the beginning of a schema's module.
    #[expect(unused_variables, reason = "the default generates nothing")]
    fn visit_schema(&self, ctx: &SchemaCtx) -> Result<TokenStream> {
        Ok(TokenStream::new())
    }

    /// Generates items for a definition, which has been lowered to `ty`.
    fn visit_def(&self, ctx: &SchemaCtx, ty: &RsType) -> Result<TokenStream>;
}

/// The built-in plugin called `name`.
pub fn get(name: &str) -> Option<Arc<dyn Plugin + Sync>> {
    match name {
        "types" => Some(Arc::new(types::Types)),
        "builder" => Some(Arc::new(builder::Builder)),
        "serde" => Some(Arc::new(serde::Serde)),
        "schemars" => Some(Arc::new(schemars::Schemars)),
        _ => None,
    }
}
