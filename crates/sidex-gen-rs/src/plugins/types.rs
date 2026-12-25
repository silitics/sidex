//! Plugin generating Rust types and the traits of the `sidex` runtime crate.

use proc_macro2::TokenStream;
use quote::quote;
use sidex_attrs_rust::deprecated_attr;
use sidex_gen::diagnostics::Result;

use super::Plugin;
use crate::codec;
use crate::context::BundleCtx;
use crate::context::SchemaCtx;
use crate::group_traits;
use crate::model::RsCase;
use crate::model::RsField;
use crate::model::RsType;
use crate::model::RsTypeKind;

/// The `types` plugin, which is always active.
pub struct Types;

impl Plugin for Types {
    fn visit_bundle(&self, ctx: &BundleCtx) -> Result<TokenStream> {
        group_traits::define_traits(ctx)
    }

    fn visit_def(&self, ctx: &SchemaCtx, ty: &RsType) -> Result<TokenStream> {
        let mut items = type_item(ctx, ty);
        items.extend(codec::impl_traits(ctx, ty)?);
        items.extend(group_traits::impl_traits(ctx, ty)?);
        Ok(items)
    }
}

/// Generates the definition of the type.
fn type_item(ctx: &SchemaCtx, ty: &RsType) -> TokenStream {
    let RsType {
        ident,
        vars,
        docs,
        attrs,
        ..
    } = ty;
    let params = quote! { <#(#vars,)*> };
    match &ty.kind {
        RsTypeKind::Alias(aliased) => {
            quote! {
                #[doc = #docs]
                #attrs
                pub type #ident #params = #aliased;
            }
        }
        RsTypeKind::Wrapper(wrapped) => {
            // Rust does not allow implementing foreign traits for type variables.
            let types = ty.def.types();
            let is_type_var = types
                .iter()
                .any(|typ| ctx.bundle_ctx.unit.type_def(typ).is_none());
            let into_wrapped = (!is_type_var).then(|| {
                quote! {
                    impl #params ::std::convert::From<#ident #params> for #wrapped {
                        fn from(wrapped: #ident #params) -> Self {
                            wrapped.0
                        }
                    }
                }
            });
            quote! {
                #[doc = #docs]
                #attrs
                pub struct #ident #params (pub(crate) #wrapped);

                #into_wrapped
            }
        }
        RsTypeKind::Record(fields) => {
            let fields = fields.iter().map(field);
            quote! {
                #[doc = #docs]
                #attrs
                pub struct #ident #params {
                    #(#fields)*
                }
            }
        }
        RsTypeKind::Variant(variant) => {
            let cases = variant.cases.iter().map(case);
            quote! {
                #[doc = #docs]
                #attrs
                pub enum #ident #params {
                    #(#cases)*
                }
            }
        }
    }
}

/// Generates a field of a struct.
fn field(field: &RsField) -> TokenStream {
    let RsField {
        ident,
        docs,
        visibility,
        ty,
        ..
    } = field;
    let deprecated = deprecated_attr(&field.stability);
    quote! {
        #[doc = #docs]
        #deprecated
        #visibility #ident: #ty,
    }
}

/// Generates a case of an enum.
fn case(case: &RsCase) -> TokenStream {
    let RsCase { ident, docs, .. } = case;
    let deprecated = deprecated_attr(&case.stability);
    let payload = case.payload.as_ref().map(|ty| quote! { (#ty) });
    quote! {
        #[doc = #docs]
        #deprecated
        #ident #payload,
    }
}
