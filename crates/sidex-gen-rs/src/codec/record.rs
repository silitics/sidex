//! Shape, encoding, and decoding of records.
//!
//! The runtime identifies fields by their position in the shape. Encoders ask a
//! `RecordView` for the value of a field. Decoders call back with the position
//! of each field in the input, whose value the generated code stores until the
//! record is complete.

use proc_macro2::TokenStream;
use quote::format_ident;
use quote::quote;
use sidex_gen::diagnostics::Result;

use super::Codec;
use super::decode_params;
use super::encode_params;
use super::rules;
use super::shape;
use crate::model::RsField;
use crate::model::RsType;

/// Generates the code for a record with the given fields.
pub(crate) fn codec(ty: &RsType, fields: &[RsField]) -> Result<Codec> {
    let shapes = fields.iter().map(field_shape).collect::<Result<Vec<_>>>()?;
    Ok(Codec {
        shape_kind: quote! {
            ::sidex::shape::ShapeKind::Record(::sidex::shape::RecordShape::new(&[
                #(#shapes),*
            ]))
        },
        encode: impl_encode(ty, fields),
        decode: impl_decode(ty, fields),
    })
}

/// Generates the shape of a field.
fn field_shape(field: &RsField) -> Result<TokenStream> {
    let name = field.def.name.as_str();
    let ty = &field.inner_ty;
    let json_attrs = &field.json_attrs;
    let mut builders = shape::builders(field.def.docs.as_ref(), &field.def.attrs, &field.stability);
    builders.extend(rules::builder(&field.def.typed_attrs)?);
    if field.def.is_optional {
        builders.extend(quote! { .optional() });
    }
    if field.json_name != name {
        let json_name = &field.json_name;
        builders.extend(quote! { .json_name(#json_name) });
    }
    if !json_attrs.aliases.is_empty() {
        let aliases = &json_attrs.aliases;
        builders.extend(quote! { .json_aliases(&[#(#aliases),*]) });
    }
    if json_attrs.inline {
        builders.extend(quote! { .json_inline() });
    }
    Ok(quote! {
        ::sidex::shape::FieldShape::new(
            #name,
            ::sidex::shape::shape_of::<#ty>,
        ) #builders
    })
}

/// Generates the implementations of `Encode` and `RecordView`.
fn impl_encode(ty: &RsType, fields: &[RsField]) -> TokenStream {
    let arms = fields.iter().enumerate().map(|(index, field)| {
        let ident = &field.ident;
        if field.def.is_optional {
            quote! {
                #index => self.#ident.as_ref().map(|value| ::sidex::Encode::encode(value)),
            }
        } else {
            quote! {
                #index => ::std::option::Option::Some(::sidex::Encode::encode(&self.#ident)),
            }
        }
    });
    let self_ty = ty.self_ty();
    let params = encode_params(ty);
    quote! {
        #[automatically_derived]
        impl<#params> ::sidex::Encode for #self_ty {
            fn encode(&self) -> ::sidex::View<'_> {
                ::sidex::View::Record(self)
            }
        }

        #[automatically_derived]
        #[allow(deprecated)]
        impl<#params> ::sidex::encode::RecordView for #self_ty {
            fn shape(&self) -> &'static ::sidex::Shape {
                <Self as ::sidex::Shaped>::SHAPE
            }

            fn field(&self, index: usize) -> ::std::option::Option<::sidex::View<'_>> {
                match index {
                    #(#arms)*
                    _ => ::std::option::Option::None,
                }
            }
        }
    }
}

/// Generates the implementation of `Decode`.
fn impl_decode(ty: &RsType, fields: &[RsField]) -> TokenStream {
    let mut locals = Vec::new();
    let mut arms = Vec::new();
    let mut init = Vec::new();
    for (index, field) in fields.iter().enumerate() {
        let RsField {
            ident, inner_ty, ..
        } = field;
        let local = format_ident!("__field_{}", index);
        locals.push(quote! {
            let mut #local = ::std::option::Option::<#inner_ty>::None;
        });
        arms.push(quote! {
            #index => #local = ::std::option::Option::Some(
                <#inner_ty as ::sidex::Decode>::decode(decoder)?,
            ),
        });
        init.push(if field.def.is_optional {
            quote! { #ident: #local, }
        } else {
            let missing = format!("missing field `{}`", field.json_name);
            quote! {
                #ident: #local.ok_or_else(|| ::sidex::DecodeError::new(#missing))?,
            }
        });
    }
    let self_ty = ty.self_ty();
    let params = decode_params(ty);
    quote! {
        #[automatically_derived]
        #[allow(deprecated)]
        impl<#params> ::sidex::Decode for #self_ty {
            fn decode(
                decoder: &mut dyn ::sidex::Decoder,
            ) -> ::std::result::Result<Self, ::sidex::DecodeError> {
                #(#locals)*
                decoder.record(
                    <Self as ::sidex::Shaped>::SHAPE,
                    &mut |index, decoder| {
                        match index {
                            #(#arms)*
                            _ => {}
                        }
                        ::std::result::Result::Ok(())
                    },
                )?;
                ::std::result::Result::Ok(Self { #(#init)* })
            }
        }
    }
}
