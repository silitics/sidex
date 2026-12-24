//! Generation of the Rust types of definitions and their implementations of
//! `Decode`, `Encode`, and `MapKey`.
//!
//! [`generate`] dispatches to the methods of [`DefGenerator`], which the
//! submodules define for each kind of definition.

mod generics;
mod newtype;
mod record;
mod variant;

use proc_macro2::Ident;
use proc_macro2::TokenStream;
use quote::quote;
use sidex_attrs_api::Stability;
use sidex_attrs_api::render_doc_prelude;
use sidex_attrs_api::render_group_prelude;
use sidex_attrs_api::stability_of;
use sidex_attrs_rust::deprecated_attr;
use sidex_attrs_rust::rust_ident;
use sidex_attrs_rust::rustdoc_text;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::context::Ctx;
use crate::context::with_args;

/// Generates the Rust type of a definition and its implementations.
pub(crate) fn generate(ctx: &Ctx<'_>, def_ref: ir::DefRef) -> Result<TokenStream> {
    let def = &ctx.unit[def_ref];
    let keyed = ctx.keyed_vars(def_ref.def);
    let generator = DefGenerator {
        ctx,
        def,
        ident: rust_ident(def.name.as_str())?,
        stability: stability_of(&def.typed_attrs)?,
        borrows: ctx.def_borrows(def_ref),
        vars: def
            .vars
            .iter()
            .enumerate()
            .map(|(index, var)| Ok((rust_ident(var.name.as_str())?, keyed.contains(&index))))
            .collect::<Result<_>>()?,
    };
    if let Some(rust_type) = ctx.parse_configured_type(def_ref)? {
        let vars = def.vars.iter().map(|var| rust_ident(var.name.as_str()));
        let args = vars.collect::<Result<Vec<_>>>()?;
        return Ok(generator.type_alias(&with_args(rust_type, &args)));
    }
    match &def.kind {
        ir::DefKind::RecordType(record) => generator.record(record),
        ir::DefKind::VariantType(variant) => generator.variant(variant),
        ir::DefKind::WrapperType(wrapper) => generator.wrapper(wrapper),
        ir::DefKind::TypeAlias(alias) => generator.alias(alias),
        ir::DefKind::OpaqueType(_) => generator.opaque(),
    }
}

/// Generator for one definition.
struct DefGenerator<'g, 'cx> {
    ctx: &'g Ctx<'cx>,
    def: &'g ir::Def,
    ident: Ident,
    stability: Stability,
    /// Indicates whether the Rust type takes the lifetime `'a`.
    borrows: bool,
    /// Type variables and whether they are used as keys of maps.
    vars: Vec<(Ident, bool)>,
}

impl DefGenerator<'_, '_> {
    /// Resolves a type used in the definition to its Rust type.
    fn resolve(&self, typ: &ir::Type) -> Result<TokenStream> {
        self.ctx.resolve(self.def.schema, self.def, typ)
    }

    /// Returns the documentation attribute of the definition.
    fn docs(&self) -> TokenStream {
        docs(
            &self.stability,
            &render_group_prelude(self.ctx.unit, self.def),
            self.def.docs.as_ref(),
        )
    }

    /// Returns the documentation, derives, and deprecation of the definition.
    fn meta(&self) -> Result<TokenStream> {
        let docs = self.docs();
        let mut derives = vec![quote! { Clone }, quote! { Copy }];
        for derive in &self.ctx.cfg.derive {
            if derive == "Clone" || derive == "Copy" {
                continue;
            }
            let path = syn::parse_str::<syn::Path>(derive).map_err(|error| {
                Diagnostic::error(format!("Invalid trait `{derive}` to derive: {error}."))
            })?;
            derives.push(quote! { #path });
        }
        let deprecated = deprecated_attr(&self.stability);
        Ok(quote! {
            #docs
            #[derive(#(#derives),*)]
            #deprecated
        })
    }
}

/// Returns the documentation attribute composed from the stability, group
/// membership, and docs, or nothing if there is no documentation.
fn docs(stability: &Stability, groups: &str, docs: Option<&ir::Docs>) -> TokenStream {
    let docs = format!(
        "{}{groups}{}",
        render_doc_prelude(stability),
        rustdoc_text(docs.map(|docs| docs.as_str()).unwrap_or_default())
    );
    if docs.is_empty() {
        return TokenStream::new();
    }
    quote! { #[doc = #docs] }
}
