//! Generation of tuple structs and type aliases for wrappers, aliases, and
//! opaque types.

use proc_macro2::TokenStream;
use quote::quote;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use super::DefGenerator;
use crate::context::OpaqueRepr;
use crate::context::runtime;

impl DefGenerator<'_, '_> {
    /// Generates the tuple struct for a wrapper and its implementations.
    pub(crate) fn wrapper(&self, wrapper: &ir::WrapperTypeDef) -> Result<TokenStream> {
        let wrapped = self.resolve(&wrapper.wrapped)?;
        let map_key = self
            .ctx
            .implements_map_key(&wrapper.wrapped)?
            .then(|| self.map_key(&wrapped));
        self.newtype(&wrapped, map_key)
    }

    /// Generates the type alias for an alias.
    pub(crate) fn alias(&self, alias: &ir::TypeAliasDef) -> Result<TokenStream> {
        Ok(self.type_alias(&self.resolve(&alias.aliased)?))
    }

    /// Generates the tuple struct for an opaque type and its implementations.
    pub(crate) fn opaque(&self) -> Result<TokenStream> {
        if !self.vars.is_empty() {
            return Err(Box::new(
                Diagnostic::error(format!(
                    "Generic opaque type `{}` needs a Rust type.",
                    self.ctx.unit.def_path(self.def)
                ))
                .with_help(
                    "Add the type to the `types.table` setting of the `rust-embedded` backend.",
                ),
            ));
        }
        let repr = OpaqueRepr::of(self.def)?;
        let inner = repr.rust_type();
        let map_key = (repr == OpaqueRepr::Str).then(|| self.map_key(&inner));
        self.newtype(&inner, map_key)
    }

    /// Generates a type alias for the given type.
    pub(crate) fn type_alias(&self, target: &TokenStream) -> TokenStream {
        let docs = self.docs();
        let ident = &self.ident;
        let generics = self.type_args();
        quote! {
            #docs
            pub type #ident #generics = #target;
        }
    }

    /// Generates the implementation of `MapKey` for a newtype of `inner`.
    fn map_key(&self, inner: &TokenStream) -> TokenStream {
        let rt = runtime();
        let key_generics = self.key_generics();
        let self_ty = self.self_ty();
        quote! {
            #[automatically_derived]
            impl #key_generics #rt::MapKey<'a> for #self_ty {
                fn decode_key(
                    key: #rt::types::Str<'a>,
                ) -> ::core::result::Result<Self, #rt::DecodeErrorKind> {
                    <#inner as #rt::MapKey<'a>>::decode_key(key).map(Self)
                }

                fn encode_key(
                    &self,
                    writer: &mut #rt::json::Writer<'_>,
                ) -> ::core::result::Result<(), #rt::EncodeError> {
                    #rt::MapKey::encode_key(&self.0, writer)
                }
            }
        }
    }

    /// Generates a tuple struct wrapping a type with the same representation.
    fn newtype(&self, inner: &TokenStream, map_key: Option<TokenStream>) -> Result<TokenStream> {
        let rt = runtime();
        let ident = &self.ident;
        let meta = self.meta()?;
        let decl_generics = self.decl_generics();
        let self_ty = self.self_ty();
        let decode_generics = self.decode_generics();
        let encode_generics = self.encode_generics();
        Ok(quote! {
            #meta
            pub struct #ident #decl_generics(pub #inner);

            #[automatically_derived]
            impl #decode_generics #rt::Decode<'a> for #self_ty {
                fn decode(
                    reader: &mut #rt::json::Reader<'a>,
                ) -> ::core::result::Result<Self, #rt::DecodeError> {
                    <#inner as #rt::Decode<'a>>::decode(reader).map(Self)
                }
            }

            #[automatically_derived]
            impl #encode_generics #rt::Encode for #self_ty {
                fn encode(
                    &self,
                    writer: &mut #rt::json::Writer<'_>,
                ) -> ::core::result::Result<(), #rt::EncodeError> {
                    #rt::Encode::encode(&self.0, writer)
                }

                fn encode_fields(
                    &self,
                    object: &mut #rt::json::ObjectWriter<'_, '_>,
                ) -> ::core::result::Result<(), #rt::EncodeError> {
                    #rt::Encode::encode_fields(&self.0, object)
                }
            }

            #map_key
        })
    }
}
