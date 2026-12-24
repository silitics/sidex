//! Plugin implementing `serde::Serialize` and `serde::Deserialize` for Sidex
//! types.
//!
//! The implementations use the JSON representation through `sidex::serde`, which
//! requires the `serde-1` feature of the `sidex` crate.

use proc_macro2::TokenStream;
use quote::quote;
use sidex_gen::diagnostics::Result;

use super::Plugin;
use crate::context::SchemaCtx;
use crate::model::RsType;
use crate::model::RsTypeKind;

/// The `serde` plugin.
pub struct Serde;

impl Plugin for Serde {
    fn visit_def(&self, _: &SchemaCtx, ty: &RsType) -> Result<TokenStream> {
        if matches!(ty.kind, RsTypeKind::Alias(_)) {
            return Ok(TokenStream::new());
        }
        let self_ty = ty.self_ty();
        let encode_params = ty.impl_params(&quote! { ::sidex::Shaped + ::sidex::Encode });
        let decode_params = ty.impl_params(&quote! { ::sidex::Shaped + ::sidex::Decode });
        Ok(quote! {
            #[automatically_derived]
            impl<#encode_params> ::serde::Serialize for #self_ty {
                fn serialize<__S: ::serde::Serializer>(
                    &self,
                    serializer: __S,
                ) -> ::std::result::Result<__S::Ok, __S::Error> {
                    ::sidex::serde::serialize(self, serializer)
                }
            }

            #[automatically_derived]
            impl<'de, #decode_params> ::serde::Deserialize<'de> for #self_ty {
                fn deserialize<__D: ::serde::Deserializer<'de>>(
                    deserializer: __D,
                ) -> ::std::result::Result<Self, __D::Error> {
                    ::sidex::serde::deserialize(deserializer)
                }
            }
        })
    }
}
