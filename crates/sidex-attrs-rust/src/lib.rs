#![doc = include_str!("../README.md")]
//!
//! The attributes are defined in [`lib/rust/schemas/attrs.sidex`](https://github.com/silitics/sidex/blob/main/crates/sidex-core/lib/rust/schemas/attrs.sidex).
//! The Rust generators read them with [`type_attrs`] and [`field_attrs`], which
//! parse Rust syntax in the arguments into tokens. The generators also share
//! [`rust_ident`], [`deprecated_attr`], and [`rustdoc_text`] for emitting code.

mod docs;
mod generated;
mod syntax;

use proc_macro2::TokenStream;
use quote::ToTokens;
use quote::quote;
use sidex_diagnostics::Diagnostic;
use sidex_diagnostics::Result;
use sidex_ir as ir;

pub use crate::docs::rustdoc_text;
pub use crate::generated::attrs as raw;
pub use crate::syntax::deprecated_attr;
pub use crate::syntax::rust_ident;

/// Name of the plugin in the typed attributes of the IR.
const PLUGIN: &str = "rust";

/// Rust attributes of a definition.
#[derive(Clone, Debug, Default)]
pub struct TypeAttrs {
    /// The Rust type that an opaque type stands for.
    pub typ: Option<TokenStream>,
    /// Paths of additional traits to derive.
    pub derives: Vec<TokenStream>,
    /// Additional outer attributes without the surrounding `#[...]`.
    pub attrs: Vec<TokenStream>,
}

/// Rust attributes of a record field.
#[derive(Clone, Debug, Default)]
pub struct FieldAttrs {
    /// Visibility of the Rust field.
    pub visibility: Visibility,
    /// Paths of generic types wrapping the type of the field, from the
    /// innermost to the outermost.
    pub wrappers: Vec<TokenStream>,
    /// Name of the Rust field, if it differs from the name in the schema.
    pub name: Option<String>,
}

/// Visibility of a Rust field.
#[derive(Clone, Copy, Debug, Default)]
pub enum Visibility {
    /// `#[rust(pub)]`
    #[default]
    Pub,
    /// `#[rust(pub(crate))]`
    Crate,
    /// `#[rust(pub(super))]`
    Super,
    /// `#[rust(private)]`
    Private,
}

impl ToTokens for Visibility {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            Visibility::Pub => tokens.extend(quote! { pub }),
            Visibility::Crate => tokens.extend(quote! { pub(crate) }),
            Visibility::Super => tokens.extend(quote! { pub(super) }),
            Visibility::Private => {}
        }
    }
}

/// Reads the Rust attributes of `def`.
pub fn type_attrs(def: &ir::Def) -> Result<TypeAttrs> {
    let Some(raw) = ir::decode_typed_attrs::<raw::TypeAttrs>(&def.typed_attrs, PLUGIN)? else {
        return Ok(TypeAttrs::default());
    };
    let parse_all = |sources: Option<Vec<String>>, attr| {
        sources
            .unwrap_or_default()
            .iter()
            .map(|source| parse_tokens(source, attr))
            .collect::<Result<_>>()
    };
    Ok(TypeAttrs {
        typ: raw
            .typ
            .map(|typ| parse_tokens(&typ, "type = \"...\""))
            .transpose()?,
        derives: parse_all(raw.derive, "derive(...)")?,
        attrs: parse_all(raw.attr, "attr(...)")?,
    })
}

/// Reads the Rust attributes of `field`.
pub fn field_attrs(field: &ir::Field) -> Result<FieldAttrs> {
    let Some(raw) = ir::decode_typed_attrs::<raw::FieldAttrs>(&field.typed_attrs, PLUGIN)? else {
        return Ok(FieldAttrs::default());
    };
    let is_private = raw.is_private.unwrap_or(false);
    let visibility = match raw.is_pub {
        Some(_) if is_private => {
            return Err(Box::new(Diagnostic::error(
                "`#[rust(pub)]` and `#[rust(private)]` cannot both apply to the same field.",
            )));
        }
        Some(scope) if scope.is_crate.unwrap_or(false) => Visibility::Crate,
        Some(scope) if scope.is_super.unwrap_or(false) => Visibility::Super,
        Some(_) => Visibility::Pub,
        None if is_private => Visibility::Private,
        None => Visibility::default(),
    };
    let mut wrappers = Vec::new();
    for (is_wrapped, wrapper) in [
        (raw.is_box, quote! { ::std::boxed::Box }),
        (raw.is_arc, quote! { ::std::sync::Arc }),
        (raw.is_rc, quote! { ::std::rc::Rc }),
    ] {
        if is_wrapped.unwrap_or(false) {
            wrappers.push(wrapper);
        }
    }
    if let Some(wrapper) = raw.wrap {
        wrappers.push(parse_tokens(&wrapper, "wrap = \"...\"")?);
    }
    Ok(FieldAttrs {
        visibility,
        wrappers,
        name: raw.name,
    })
}

/// Parses Rust source text in the argument of the attribute `#[rust(<attr>)]`.
fn parse_tokens(source: &str, attr: &str) -> Result<TokenStream> {
    source.parse().map_err(|error| {
        Box::new(Diagnostic::error(format!(
            "Invalid token stream in `#[rust({attr})]`: {error}"
        )))
    })
}
