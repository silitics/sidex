//! Shape, encoding, and decoding of wrappers.

use proc_macro2::TokenStream;
use quote::quote;

use super::Codec;
use super::decode_params;
use super::encode_params;
use crate::model::RsType;

/// Generates the code for a wrapper of the type `wrapped`, which has the same
/// representation.
pub(crate) fn codec(ty: &RsType, wrapped: &TokenStream) -> Codec {
    let self_ty = ty.self_ty();
    let encode_params = encode_params(ty);
    let decode_params = decode_params(ty);
    Codec {
        shape_kind: quote! {
            ::sidex::shape::ShapeKind::Wrapper(::sidex::shape::shape_of::<#wrapped>)
        },
        encode: quote! {
            #[automatically_derived]
            impl<#encode_params> ::sidex::Encode for #self_ty {
                fn encode(&self) -> ::sidex::View<'_> {
                    ::sidex::Encode::encode(&self.0)
                }
            }
        },
        decode: quote! {
            #[automatically_derived]
            impl<#decode_params> ::sidex::Decode for #self_ty {
                fn decode(
                    decoder: &mut dyn ::sidex::Decoder,
                ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
                    ::std::result::Result::Ok(Self(
                        <#wrapped as ::sidex::Decode>::decode(decoder)?,
                    ))
                }
            }
        },
    }
}
