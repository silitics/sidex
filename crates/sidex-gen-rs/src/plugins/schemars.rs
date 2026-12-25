//! Plugin implementing `schemars::JsonSchema` for Sidex types.
//!
//! The schemas describe the JSON representation and come from the types' shapes
//! through `sidex::formats::json::schemars_schema`, which requires the
//! `schemars-1` feature of the `sidex` crate.

use proc_macro2::TokenStream;
use quote::quote;
use sidex_gen::diagnostics::Result;

use super::Plugin;
use crate::context::SchemaCtx;
use crate::model::RsType;
use crate::model::RsTypeKind;

/// The `schemars` plugin.
pub struct Schemars;

impl Plugin for Schemars {
    fn visit_def(&self, _: &SchemaCtx, ty: &RsType) -> Result<TokenStream> {
        if matches!(ty.kind, RsTypeKind::Alias(_)) {
            return Ok(TokenStream::new());
        }
        let self_ty = ty.self_ty();
        let params = ty.impl_params(&quote! { ::sidex::Shaped });
        Ok(quote! {
            #[automatically_derived]
            impl<#params> ::schemars::JsonSchema for #self_ty {
                fn schema_name() -> ::std::borrow::Cow<'static, str> {
                    ::std::borrow::Cow::Owned(<Self as ::sidex::Shaped>::SHAPE.to_string())
                }

                fn json_schema(generator: &mut ::schemars::SchemaGenerator) -> ::schemars::Schema {
                    ::sidex::formats::json::schemars_schema(<Self as ::sidex::Shaped>::SHAPE, generator)
                }
            }
        })
    }
}
