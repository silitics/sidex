//! Resolution of Sidex types to Rust types.
//!
//! Generated types take the lifetime `'a` if they borrow, that is, if they
//! contain a type borrowing from the input, such as a string. Type variables
//! used as keys of maps need the `MapKey` bound. Both properties propagate
//! through the definitions using a type, so they are computed for all
//! definitions up front.

use std::collections::BTreeSet;

use proc_macro2::TokenStream;
use proc_macro2::TokenTree;
use quote::ToTokens;
use quote::quote;
use sidex_attrs_json::opaque_type_attrs;
use sidex_attrs_json::types::JsonShape;
use sidex_attrs_json::types::JsonType;
use sidex_attrs_rust::rust_ident;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;
use sidex_gen::ir::Builtin;

use crate::config::Config;

/// Path of the runtime crate in generated code.
pub(crate) fn runtime() -> TokenStream {
    quote! { ::sidex_embedded }
}

/// Representation of an opaque type without a configured Rust type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpaqueRepr {
    /// String.
    Str,
    /// Boolean.
    Bool,
    /// Any JSON value.
    Json,
}

impl OpaqueRepr {
    /// Returns the representation implied by the opaque type's JSON type.
    pub(crate) fn of(def: &ir::Def) -> Result<Self> {
        let Some(union) = opaque_type_attrs(def)?.typ else {
            return Ok(Self::Json);
        };
        Ok(match union.classify() {
            JsonShape::Single(JsonType::String) => Self::Str,
            JsonShape::Single(JsonType::Boolean) => Self::Bool,
            _ => Self::Json,
        })
    }

    pub(crate) fn rust_type(self) -> TokenStream {
        let rt = runtime();
        match self {
            Self::Str => quote! { #rt::types::Str<'a> },
            Self::Bool => quote! { bool },
            Self::Json => quote! { #rt::types::Json<'a> },
        }
    }
}

/// Context for generating the code of a bundle.
pub(crate) struct Ctx<'cx> {
    pub(crate) cfg: &'cx Config,
    pub(crate) unit: &'cx ir::Ir,
    pub(crate) bundle: ir::BundleIdx,
    /// Indicates for each definition whether its Rust type borrows.
    borrows: Vec<bool>,
    /// Type variables of each definition that are used as keys of maps.
    keyed: Vec<BTreeSet<usize>>,
}

impl<'cx> Ctx<'cx> {
    pub(crate) fn new(cfg: &'cx Config, unit: &'cx ir::Ir, bundle: ir::BundleIdx) -> Result<Self> {
        let mut ctx = Self {
            cfg,
            unit,
            bundle,
            borrows: vec![false; unit.defs.len()],
            keyed: vec![BTreeSet::new(); unit.defs.len()],
        };
        // Borrowing only ever becomes true and the sets of keyed variables
        // only grow, so iterating until nothing changes reaches a fixed point.
        loop {
            let mut changed = false;
            for (idx, def) in unit.defs.iter().enumerate() {
                if !ctx.borrows[idx] && ctx.compute_borrows(idx, def)? {
                    ctx.borrows[idx] = true;
                    changed = true;
                }
                let mut keyed = ctx.keyed[idx].clone();
                for typ in def.types() {
                    ctx.collect_keyed(typ, &mut keyed);
                }
                if keyed != ctx.keyed[idx] {
                    ctx.keyed[idx] = keyed;
                    changed = true;
                }
            }
            if !changed {
                return Ok(ctx);
            }
        }
    }

    /// Indicates whether the Rust type of the definition borrows.
    pub(crate) fn def_borrows(&self, def: ir::DefRef) -> bool {
        self.borrows[def.def.idx()]
    }

    /// Indicates whether the Rust type of a type borrows.
    pub(crate) fn type_borrows(&self, typ: &ir::Type) -> bool {
        match &typ.kind {
            ir::TypeKind::TypeVar(_) => false,
            ir::TypeKind::Instance(instance) => {
                self.def_borrows(instance.def)
                    || instance.subst.iter().any(|typ| self.type_borrows(typ))
            }
        }
    }

    /// Indices of the definition's type variables used as keys of maps.
    pub(crate) fn keyed_vars(&self, def: ir::DefIdx) -> &BTreeSet<usize> {
        &self.keyed[def.idx()]
    }

    /// Returns the configured Rust type of a definition.
    pub(crate) fn configured_type(&self, def: ir::DefRef) -> Option<&'cx str> {
        self.cfg
            .types
            .table
            .get(&self.unit.def_path(&self.unit[def]).to_string())
            .map(String::as_str)
    }

    /// Parses the configured Rust type of a definition.
    pub(crate) fn parse_configured_type(&self, def: ir::DefRef) -> Result<Option<syn::Type>> {
        let Some(rust_type) = self.configured_type(def) else {
            return Ok(None);
        };
        syn::parse_str(rust_type).map(Some).map_err(|error| {
            Box::new(Diagnostic::error(format!(
                "Invalid Rust type `{rust_type}` for `{}`: {error}.",
                self.unit.def_path(&self.unit[def])
            )))
        })
    }

    /// Resolves a type used in `def` of `schema` to its Rust type.
    pub(crate) fn resolve(
        &self,
        schema: ir::SchemaIdx,
        def: &ir::Def,
        typ: &ir::Type,
    ) -> Result<TokenStream> {
        let instance = match &typ.kind {
            ir::TypeKind::TypeVar(var) => {
                let ident = rust_ident(def[var.idx].name.as_str())?;
                return Ok(quote! { #ident });
            }
            ir::TypeKind::Instance(instance) => instance,
        };
        let args = instance
            .subst
            .iter()
            .map(|typ| self.resolve(schema, def, typ))
            .collect::<Result<Vec<_>>>()?;
        let lifetime = self.def_borrows(instance.def).then(|| quote! { 'a, });
        let generics = if lifetime.is_some() || !args.is_empty() {
            quote! { <#lifetime #(#args,)*> }
        } else {
            quote! {}
        };
        if let Some(rust_type) = self.parse_configured_type(instance.def)? {
            return Ok(with_args(rust_type, &args));
        }
        let target = &self.unit[instance.def];
        if let Some(builtin) = self.unit.builtin(target) {
            return Ok(builtin_type(builtin, &args));
        }
        let ident = rust_ident(target.name.as_str())?;
        let schema_ident = rust_ident(&self.unit[instance.def.schema].name)?;
        if instance.def.bundle == self.bundle {
            return Ok(if instance.def.schema == schema {
                quote! { #ident #generics }
            } else {
                quote! { super::#schema_ident::#ident #generics }
            });
        }
        let bundle_name = &self.unit[instance.def.bundle].metadata.name;
        let Some(external) = self.cfg.external.get(bundle_name) else {
            return Err(Box::new(
                Diagnostic::error(format!(
                    "No Rust module configured for bundle `{bundle_name}`, which `{}` belongs to.",
                    self.unit.def_path(target)
                ))
                .with_help(format!(
                    "Add `{bundle_name}` to the `external` setting of the `rust-embedded` backend."
                )),
            ));
        };
        let external = syn::parse_str::<syn::Path>(external).map_err(|error| {
            Diagnostic::error(format!(
                "Invalid Rust path `{external}` for bundle `{bundle_name}`: {error}."
            ))
        })?;
        Ok(quote! { #external::#schema_ident::#ident #generics })
    }

    /// Indicates whether the Rust type of a type is known to implement
    /// `MapKey`, which configured types are not.
    pub(crate) fn implements_map_key(&self, typ: &ir::Type) -> Result<bool> {
        let instance = match &self.unit.resolve_aliases(typ).kind {
            ir::TypeKind::TypeVar(_) => return Ok(true),
            ir::TypeKind::Instance(instance) => instance.clone(),
        };
        if self.configured_type(instance.def).is_some() {
            return Ok(false);
        }
        let def = &self.unit[instance.def];
        if let Some(builtin) = self.unit.builtin(def) {
            return Ok(is_map_key(builtin));
        }
        Ok(match &def.kind {
            ir::DefKind::WrapperType(wrapper) if def.vars.is_empty() => {
                self.implements_map_key(&wrapper.wrapped)?
            }
            ir::DefKind::OpaqueType(_) => OpaqueRepr::of(def)? == OpaqueRepr::Str,
            _ => false,
        })
    }

    fn compute_borrows(&self, idx: usize, def: &ir::Def) -> Result<bool> {
        let def_ref = ir::DefRef {
            bundle: self.unit.schemas[def.schema.idx()].bundle,
            schema: def.schema,
            def: ir::DefIdx::from(idx),
        };
        if let Some(rust_type) = self.parse_configured_type(def_ref)? {
            return Ok(mentions_lifetime(rust_type.into_token_stream()));
        }
        if let Some(builtin) = self.unit.builtin(def) {
            return Ok(borrows(builtin));
        }
        if let ir::DefKind::OpaqueType(_) = def.kind {
            return Ok(OpaqueRepr::of(def)? != OpaqueRepr::Bool);
        }
        Ok(def.types().iter().any(|typ| self.type_borrows(typ)))
    }

    /// Adds the type variables that `typ` uses as keys of maps.
    fn collect_keyed(&self, typ: &ir::Type, keyed: &mut BTreeSet<usize>) {
        let ir::TypeKind::Instance(instance) = &typ.kind else {
            return;
        };
        let var = |index: usize| {
            match instance.subst.get(index).map(|typ| &typ.kind) {
                Some(ir::TypeKind::TypeVar(var)) => Some(var.idx.idx()),
                _ => None,
            }
        };
        if self.unit.builtin(&self.unit[instance.def]) == Some(Builtin::Map) {
            keyed.extend(var(0));
        }
        for index in &self.keyed[instance.def.def.idx()] {
            keyed.extend(var(*index));
        }
        for typ in &instance.subst {
            self.collect_keyed(typ, keyed);
        }
    }
}

/// Adds type arguments to those that a configured Rust type already has, such as
/// the lifetime in `Page<'a>`.
pub(crate) fn with_args(mut rust_type: syn::Type, args: &[impl ToTokens]) -> TokenStream {
    if let syn::Type::Path(path) = &mut rust_type
        && let Some(segment) = path.path.segments.last_mut()
        && !args.is_empty()
    {
        let existing = match &segment.arguments {
            syn::PathArguments::AngleBracketed(existing) => existing.args.iter().collect(),
            _ => Vec::new(),
        };
        segment.arguments = syn::PathArguments::AngleBracketed(syn::parse_quote! {
            <#(#existing,)* #(#args,)*>
        });
    }
    rust_type.into_token_stream()
}

/// Whether the lifetime `'a` occurs in a type.
fn mentions_lifetime(tokens: TokenStream) -> bool {
    let mut is_lifetime = false;
    tokens.into_iter().any(|token| {
        let after_quote = is_lifetime;
        is_lifetime = matches!(&token, TokenTree::Punct(punct) if punct.as_char() == '\'');
        match token {
            TokenTree::Group(group) => mentions_lifetime(group.stream()),
            TokenTree::Ident(ident) => after_quote && ident == "a",
            _ => false,
        }
    })
}

/// Whether the Rust type of a builtin borrows.
fn borrows(builtin: Builtin) -> bool {
    matches!(
        builtin,
        Builtin::String | Builtin::Bytes | Builtin::Json | Builtin::Sequence | Builtin::Map
    )
}

/// Whether a builtin can be the key of a map.
fn is_map_key(builtin: Builtin) -> bool {
    match builtin {
        Builtin::F32 | Builtin::F64 => false,
        Builtin::String | Builtin::Uuid | Builtin::Timestamp | Builtin::Date => true,
        _ => builtin.is_number(),
    }
}

/// Returns the Rust type of a builtin.
fn builtin_type(builtin: Builtin, args: &[TokenStream]) -> TokenStream {
    let rt = runtime();
    match builtin {
        Builtin::String => quote! { #rt::types::Str<'a> },
        Builtin::Bytes => quote! { #rt::types::Bytes<'a> },
        Builtin::Json => quote! { #rt::types::Json<'a> },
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
        Builtin::Uuid => quote! { #rt::types::Uuid },
        Builtin::Timestamp => quote! { #rt::types::Timestamp },
        Builtin::Date => quote! { #rt::types::Date },
        Builtin::Sequence => quote! { #rt::types::Seq<'a, #(#args),*> },
        Builtin::Map => quote! { #rt::types::Map<'a, #(#args),*> },
    }
}
