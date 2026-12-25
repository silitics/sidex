//! Context of the code being generated.
//!
//! A [`SchemaCtx`] knows by which paths a schema's module can refer to
//! definitions. [`SchemaCtx::resolve_type`] turns types of the IR into Rust
//! types.

use proc_macro2::TokenStream;
use quote::ToTokens;
use quote::quote;
use sidex_attrs_rust::rust_ident;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::config::Config;
use crate::config::OpaqueLowering;

/// Context of the code generated for a bundle.
#[derive(Clone)]
pub struct BundleCtx<'cx> {
    /// Configuration of the generator.
    pub cfg: &'cx Config,
    /// Unit containing the bundle.
    pub unit: &'cx ir::Ir,
    /// Index of the bundle.
    pub bundle_idx: ir::BundleIdx,
    /// The bundle.
    pub bundle: &'cx ir::Bundle,
}

/// Context of the module generated for a schema.
#[derive(Clone)]
pub struct SchemaCtx<'cx> {
    /// Context of the bundle containing the schema.
    pub bundle_ctx: BundleCtx<'cx>,
    /// Index of the schema.
    pub schema_idx: ir::SchemaIdx,
    /// The schema.
    pub schema: &'cx ir::Schema,
}

impl SchemaCtx<'_> {
    /// Generates the Rust type for `typ`, which occurs in the definition `def`.
    ///
    /// Fails if the configured Rust type or path is invalid, or if no path is
    /// configured for the bundle that the type belongs to.
    pub fn resolve_type(&self, def: &ir::Def, typ: &ir::Type) -> Result<TokenStream> {
        let instance = match &typ.kind {
            ir::TypeKind::TypeVar(var) => {
                return Ok(rust_ident(def[var.idx].name.as_str())?.into_token_stream());
            }
            ir::TypeKind::Instance(instance) => instance,
        };
        let mut args = instance
            .subst
            .iter()
            .map(|arg| self.resolve_type(def, arg))
            .collect::<Result<Vec<_>>>()?;
        let unit = self.bundle_ctx.unit;
        if self.bundle_ctx.cfg.opaque_lowering == OpaqueLowering::Json
            && unit.builtin(&unit[instance.def]) == Some(ir::Builtin::Map)
        {
            // Keys may otherwise lower to JSON values, which cannot be hashed.
            args[0] = quote! { ::sidex::types::Str };
        }
        let path = self.def_path(instance.def)?;
        Ok(if args.is_empty() {
            path
        } else {
            quote! { #path < #(#args , )* > }
        })
    }

    /// Generates the path of the Rust type for a definition, without arguments.
    fn def_path(&self, def_ref: ir::DefRef) -> Result<TokenStream> {
        let BundleCtx { cfg, unit, .. } = &self.bundle_ctx;
        let def = &unit[def_ref];
        let path = unit.def_path(def);
        if let Some(configured) = cfg.types.table.get(&path.to_string()) {
            let rust_type = syn::parse_str::<syn::Type>(configured).map_err(|error| {
                Diagnostic::error(format!(
                    "Invalid Rust type `{configured}` for `{path}`: {error}."
                ))
            })?;
            return Ok(rust_type.into_token_stream());
        }
        if let Some(builtin) = unit.builtin(def) {
            return Ok(builtin_type(builtin));
        }
        let ident = rust_ident(path.def)?;
        if def_ref.schema == self.schema_idx {
            return Ok(quote! { #ident });
        }
        let schema_ident = rust_ident(path.schema)?;
        if def_ref.bundle == self.bundle_ctx.bundle_idx {
            return Ok(quote! { super::#schema_ident::#ident });
        }
        let bundle = path.bundle;
        let Some(external) = cfg.external.get(bundle) else {
            return Err(Box::new(
                Diagnostic::error(format!(
                    "No Rust module configured for bundle `{bundle}`, which `{path}` belongs to."
                ))
                .with_help(format!(
                    "Add `{bundle}` to the `external` setting of the `rust` backend."
                )),
            ));
        };
        let module = syn::parse_str::<syn::Path>(external).map_err(|error| {
            Diagnostic::error(format!(
                "Invalid Rust path `{external}` for bundle `{bundle}`: {error}."
            ))
        })?;
        Ok(quote! { #module::#schema_ident::#ident })
    }
}

/// Generates the Rust type for a builtin, without arguments.
fn builtin_type(builtin: ir::Builtin) -> TokenStream {
    use ir::Builtin;

    match builtin {
        Builtin::String => quote! { ::sidex::types::Str },
        Builtin::Bytes => quote! { ::sidex::types::Bytes },
        Builtin::I8 => quote! { i8 },
        Builtin::I16 => quote! { i16 },
        Builtin::I32 => quote! { i32 },
        Builtin::I64 => quote! { i64 },
        Builtin::U8 => quote! { u8 },
        Builtin::U16 => quote! { u16 },
        Builtin::U32 => quote! { u32 },
        Builtin::U64 => quote! { u64 },
        Builtin::Idx => quote! { usize },
        Builtin::F32 => quote! { f32 },
        Builtin::F64 => quote! { f64 },
        Builtin::Bool => quote! { bool },
        Builtin::Uuid => quote! { ::sidex::types::Uuid },
        Builtin::Timestamp => quote! { ::sidex::types::Timestamp },
        Builtin::Date => quote! { ::sidex::types::Date },
        Builtin::Json => quote! { ::sidex::types::JsonValue },
        Builtin::Sequence => quote! { ::sidex::types::Seq },
        Builtin::Map => quote! { ::sidex::types::Map },
    }
}
