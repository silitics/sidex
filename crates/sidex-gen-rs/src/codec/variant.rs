//! Shape, encoding, and decoding of variants.
//!
//! The runtime identifies cases by their position in the shape. Encoders ask a
//! `VariantView` for the case and its payload. Decoders call back once with the
//! position of the case in the input.

use proc_macro2::TokenStream;
use quote::quote;
use sidex_attrs_json::JsonTaggedAttr;
use sidex_attrs_json::JsonVariantTypeAttrs;

use super::Codec;
use super::decode_params;
use super::encode_params;
use super::shape;
use crate::model::RsCase;
use crate::model::RsType;
use crate::model::RsVariant;

/// Generates the code for a variant.
pub(crate) fn codec(ty: &RsType, variant: &RsVariant) -> Codec {
    let cases = variant.cases.iter().map(case_shape);
    let tagging = tagging(&variant.json_attrs);
    Codec {
        shape_kind: quote! {
            ::sidex::shape::ShapeKind::Variant(
                ::sidex::shape::VariantShape::new(&[#(#cases),*]) #tagging
            )
        },
        encode: impl_encode(ty, &variant.cases),
        decode: impl_decode(ty, &variant.cases),
    }
}

/// Generates the shape of a case.
fn case_shape(case: &RsCase) -> TokenStream {
    let name = case.def.name.as_str();
    let payload = match &case.payload {
        Some(ty) => quote! { ::std::option::Option::Some(::sidex::shape::shape_of::<#ty>), },
        None => quote! { ::std::option::Option::None },
    };
    let mut builders = shape::builders(case.def.docs.as_ref(), &case.def.attrs, &case.stability);
    if case.json_name != name {
        let json_name = &case.json_name;
        builders.extend(quote! { .json_name(#json_name) });
    }
    if let Some(content) = &case.json_attrs.content {
        builders.extend(quote! { .json_content(#content) });
    }
    if case.json_attrs.fallback {
        builders.extend(quote! { .json_fallback() });
    }
    quote! { ::sidex::shape::CaseShape::new(#name, #payload) #builders }
}

/// Generates the `json_tagging` builder call unless the runtime's default
/// tagging applies.
fn tagging(attrs: &JsonVariantTypeAttrs) -> Option<TokenStream> {
    let JsonVariantTypeAttrs { tag, content, .. } = attrs;
    let tagging = match attrs.tagged {
        JsonTaggedAttr::Internally if tag == "tag" && content == "content" => return None,
        JsonTaggedAttr::Internally => quote! { Internal { tag: #tag, content: #content } },
        JsonTaggedAttr::Adjacently => quote! { Adjacent { tag: #tag, content: #content } },
        JsonTaggedAttr::Externally => quote! { External },
        JsonTaggedAttr::Implicitly => quote! { Implicit },
    };
    Some(quote! { .json_tagging(::sidex::formats::json::Tagging::#tagging) })
}

/// Generates the implementations of `Encode` and `VariantView`.
fn impl_encode(ty: &RsType, cases: &[RsCase]) -> TokenStream {
    let index_arms = cases.iter().enumerate().map(|(index, case)| {
        let ident = &case.ident;
        let payload = case.payload.as_ref().map(|_| quote! { (_) });
        quote! { Self::#ident #payload => #index, }
    });
    let payload_arms = cases.iter().map(|case| {
        let ident = &case.ident;
        if case.payload.is_some() {
            quote! {
                Self::#ident(value) => ::std::option::Option::Some(::sidex::Encode::encode(value)),
            }
        } else {
            quote! { Self::#ident => ::std::option::Option::None, }
        }
    });
    let self_ty = ty.self_ty();
    let params = encode_params(ty);
    quote! {
        #[automatically_derived]
        impl<#params> ::sidex::Encode for #self_ty {
            fn encode(&self) -> ::sidex::View<'_> {
                ::sidex::View::Variant(self)
            }
        }

        #[automatically_derived]
        #[allow(deprecated)]
        impl<#params> ::sidex::encode::VariantView for #self_ty {
            fn shape(&self) -> &'static ::sidex::Shape {
                <Self as ::sidex::Shaped>::SHAPE
            }

            fn case(&self) -> usize {
                match *self {
                    #(#index_arms)*
                }
            }

            fn payload(&self) -> ::std::option::Option<::sidex::View<'_>> {
                match self {
                    #(#payload_arms)*
                }
            }
        }
    }
}

/// Generates the implementation of `Decode`.
fn impl_decode(ty: &RsType, cases: &[RsCase]) -> TokenStream {
    let arms = cases.iter().enumerate().map(|(index, case)| {
        let ident = &case.ident;
        let payload = case
            .payload
            .as_ref()
            .map(|ty| quote! { (<#ty as ::sidex::Decode>::decode(decoder)?) });
        quote! { #index => Self::#ident #payload, }
    });
    let body = if cases.is_empty() {
        quote! {
            let _ = decoder;
            ::std::result::Result::Err(::sidex::DecodeError::new("variant without cases"))
        }
    } else {
        quote! {
            let mut out = ::std::option::Option::<Self>::None;
            decoder.variant(
                <Self as ::sidex::Shaped>::SHAPE,
                &mut |case, decoder| {
                    out = ::std::option::Option::Some(match case {
                        #(#arms)*
                        _ => {
                            return ::std::result::Result::Err(
                                ::sidex::DecodeError::new("unknown case"),
                            );
                        }
                    });
                    ::std::result::Result::Ok(())
                },
            )?;
            out.ok_or_else(|| ::sidex::DecodeError::new("missing case"))
        }
    };
    let self_ty = ty.self_ty();
    let params = decode_params(ty);
    quote! {
        #[automatically_derived]
        #[allow(deprecated)]
        impl<#params> ::sidex::Decode for #self_ty {
            fn decode(
                decoder: &mut dyn ::sidex::Decoder,
            ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
                #body
            }
        }
    }
}
