//! Rust types that definitions are lowered to.
//!
//! An [`RsType`] pairs a definition of the IR with everything that plugins need
//! to know about the corresponding Rust type, such as identifiers, resolved
//! types, and JSON names.

use proc_macro2::Ident;
use proc_macro2::TokenStream;
use proc_macro2::TokenTree;
use quote::quote;
use sidex_attrs_api::Stability;
use sidex_attrs_json::JsonFieldAttrs;
use sidex_attrs_json::JsonVariantAttrs;
use sidex_attrs_json::JsonVariantTypeAttrs;
use sidex_attrs_rust::Visibility;
use sidex_gen::ir;

/// Rust type generated for a definition.
#[derive(Debug, Clone)]
pub struct RsType<'ir> {
    /// The definition.
    pub def: &'ir ir::Def,
    /// Name of the type.
    pub ident: Ident,
    /// Names of the type parameters.
    pub vars: Vec<Ident>,
    /// Documentation, including the notes on groups and stability.
    pub docs: String,
    /// Lifecycle attributes of the definition.
    pub stability: Stability,
    /// Traits that the type derives.
    pub derives: Vec<TokenStream>,
    /// Outer attributes other than the documentation, including the derived traits. They
    /// do not apply to aliases.
    pub attrs: TokenStream,
    /// Definition of the type.
    pub kind: RsTypeKind<'ir>,
}

impl RsType<'_> {
    /// Whether the type derives the trait `name` of the standard library.
    pub fn derives(&self, name: &str) -> bool {
        let mut tokens = self.derives.iter().cloned().flatten();
        tokens.any(|token| matches!(token, TokenTree::Ident(ident) if ident == name))
    }

    /// Generates the type with its own type parameters as arguments.
    pub fn self_ty(&self) -> TokenStream {
        let Self { ident, vars, .. } = self;
        quote! { #ident<#(#vars),*> }
    }

    /// Generates the type parameters of an implementation that requires
    /// `bounds` for each of them, without the angle brackets.
    pub fn impl_params(&self, bounds: &TokenStream) -> TokenStream {
        let vars = &self.vars;
        quote! { #(#vars: #bounds),* }
    }
}

/// Definition of a Rust type.
#[derive(Debug, Clone)]
pub enum RsTypeKind<'ir> {
    /// Tuple struct with a single field of the given type.
    Wrapper(TokenStream),
    /// Alias of the given type.
    Alias(TokenStream),
    /// Struct with the given named fields.
    Record(Vec<RsField<'ir>>),
    /// Enum.
    Variant(RsVariant<'ir>),
}

/// Field of a struct.
#[derive(Debug, Clone)]
pub struct RsField<'ir> {
    /// The field in the schema.
    pub def: &'ir ir::Field,
    /// Name of the Rust field.
    pub ident: Ident,
    /// Documentation, including the note on stability.
    pub docs: String,
    /// Lifecycle attributes of the field.
    pub stability: Stability,
    /// Visibility of the Rust field.
    pub visibility: Visibility,
    /// JSON attributes of the field.
    pub json_attrs: JsonFieldAttrs,
    /// Name in the JSON representation.
    pub json_name: String,
    /// Type of the Rust field, which is `Option<inner_ty>` for optional fields.
    pub ty: TokenStream,
    /// Type of the value if there is one.
    pub inner_ty: TokenStream,
}

/// Enum generated for a variant.
#[derive(Debug, Clone)]
pub struct RsVariant<'ir> {
    /// JSON attributes of the variant.
    pub json_attrs: JsonVariantTypeAttrs,
    /// Cases in declaration order.
    pub cases: Vec<RsCase<'ir>>,
}

/// Case of an enum.
#[derive(Debug, Clone)]
pub struct RsCase<'ir> {
    /// The case in the schema.
    pub def: &'ir ir::Variant,
    /// Name of the case.
    pub ident: Ident,
    /// Documentation, including the note on stability.
    pub docs: String,
    /// Lifecycle attributes of the case.
    pub stability: Stability,
    /// JSON attributes of the case.
    pub json_attrs: JsonVariantAttrs,
    /// Name in the JSON representation.
    pub json_name: String,
    /// Type of the payload.
    pub payload: Option<TokenStream>,
}
