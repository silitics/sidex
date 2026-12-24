//! Generation of enums for variants.

use proc_macro2::Ident;
use proc_macro2::TokenStream;
use quote::quote;
use sidex_attrs_api::stability_of;
use sidex_attrs_json::JsonTaggedAttr;
use sidex_attrs_json::JsonVariantTypeAttrs;
use sidex_attrs_json::variant_attrs as json_variant_attrs;
use sidex_attrs_json::variant_type_attrs;
use sidex_attrs_rust::deprecated_attr;
use sidex_attrs_rust::rust_ident;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use super::DefGenerator;
use super::docs;
use crate::context::runtime;

/// Case of a variant.
struct Case {
    ident: Ident,
    docs: TokenStream,
    deprecated: TokenStream,
    payload: Option<TokenStream>,
    json_name: String,
    content: Option<String>,
    fallback: bool,
}

impl DefGenerator<'_, '_> {
    /// Generates the enum for a variant and its implementations.
    pub(crate) fn variant(&self, variant: &ir::VariantTypeDef) -> Result<TokenStream> {
        let attrs = variant_type_attrs(self.def)?;
        let cases = variant.variants.iter();
        let cases = cases
            .map(|case| self.case(&attrs, case))
            .collect::<Result<Vec<_>>>()?;
        let definitions = cases.iter().map(case_definition);
        let decode = self.decode_variant(&attrs, &cases);
        let encode = self.encode_variant(&attrs, &cases);
        let ident = &self.ident;
        let meta = self.meta()?;
        let decl_generics = self.decl_generics();
        Ok(quote! {
            #meta
            pub enum #ident #decl_generics {
                #(#definitions)*
            }

            #decode
            #encode
        })
    }

    /// Collects what the generated code needs to know about a case.
    fn case(&self, variant_attrs: &JsonVariantTypeAttrs, case: &ir::Variant) -> Result<Case> {
        let json_attrs = json_variant_attrs(case)?;
        let stability = stability_of(&case.typed_attrs)?;
        Ok(Case {
            ident: rust_ident(case.name.as_str())?,
            docs: docs(&stability, "", case.docs.as_ref()),
            deprecated: deprecated_attr(&stability),
            payload: case.typ.as_ref().map(|typ| self.resolve(typ)).transpose()?,
            json_name: variant_attrs.variant_name(case, &json_attrs),
            content: json_attrs.content,
            fallback: json_attrs.fallback,
        })
    }

    /// Generates the implementation of `Decode`.
    fn decode_variant(&self, attrs: &JsonVariantTypeAttrs, cases: &[Case]) -> TokenStream {
        let (fallback, known): (Vec<_>, Vec<_>) = cases.iter().partition(|case| case.fallback);
        let fallback = fallback.first().copied();
        let decode = match attrs.tagged {
            JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => {
                decode_tagged(attrs, &known, fallback)
            }
            JsonTaggedAttr::Externally => decode_external(&known, fallback),
            JsonTaggedAttr::Implicitly => decode_implicit(&known, fallback),
        };
        let rt = runtime();
        let self_ty = self.self_ty();
        let generics = self.decode_generics();
        quote! {
            #[automatically_derived]
            impl #generics #rt::Decode<'a> for #self_ty {
                fn decode(
                    reader: &mut #rt::json::Reader<'a>,
                ) -> ::core::result::Result<Self, #rt::DecodeError> {
                    #decode
                }
            }
        }
    }

    /// Generates the implementation of `Encode`.
    fn encode_variant(&self, attrs: &JsonVariantTypeAttrs, cases: &[Case]) -> TokenStream {
        let arms = cases.iter().map(|case| encode_arm(attrs, case));
        // Empty enums have no values, so their encoding matches on the value.
        let scrutinee = if cases.is_empty() {
            quote! { *self }
        } else {
            quote! { self }
        };
        let rt = runtime();
        let self_ty = self.self_ty();
        let generics = self.encode_generics();
        quote! {
            #[automatically_derived]
            impl #generics #rt::Encode for #self_ty {
                fn encode(
                    &self,
                    writer: &mut #rt::json::Writer<'_>,
                ) -> ::core::result::Result<(), #rt::EncodeError> {
                    match #scrutinee {
                        #(#arms)*
                    }
                }
            }
        }
    }
}

/// Generates the case of the enum.
fn case_definition(case: &Case) -> TokenStream {
    let Case {
        ident,
        docs,
        deprecated,
        ..
    } = case;
    let payload = case.payload.as_ref().map(|ty| quote! { (#ty) });
    quote! {
        #docs
        #deprecated
        #ident #payload,
    }
}

/// Generates the match arm encoding a case.
fn encode_arm(attrs: &JsonVariantTypeAttrs, case: &Case) -> TokenStream {
    let ident = &case.ident;
    if case.payload.is_none() {
        let body = encode_unit(attrs, &case.json_name);
        quote! { Self::#ident => { #body } }
    } else {
        let body = encode_payload(attrs, case);
        quote! { Self::#ident(payload) => { #body } }
    }
}

/// Generates the encoding of a case without payload.
fn encode_unit(attrs: &JsonVariantTypeAttrs, name: &str) -> TokenStream {
    let tag = &attrs.tag;
    match attrs.tagged {
        JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => {
            quote! {
                let mut object = writer.object()?;
                object.field(#tag)?.str(#name)?;
                object.end()
            }
        }
        JsonTaggedAttr::Externally | JsonTaggedAttr::Implicitly => {
            quote! { writer.str(#name) }
        }
    }
}

/// Generates the encoding of a case with the payload `payload`.
fn encode_payload(attrs: &JsonVariantTypeAttrs, case: &Case) -> TokenStream {
    let rt = runtime();
    let tag = &attrs.tag;
    let name = &case.json_name;
    let content = case.content.as_ref().unwrap_or(&attrs.content);
    let with_content = quote! {
        let mut object = writer.object()?;
        object.field(#tag)?.str(#name)?;
        #rt::Encode::encode(payload, object.field(#content)?)?;
        object.end()
    };
    match attrs.tagged {
        _ if case.fallback => quote! { #rt::Encode::encode(payload, writer) },
        JsonTaggedAttr::Internally if case.content.is_none() => {
            quote! {
                if #rt::Encode::is_record(payload) {
                    let mut object = writer.object()?;
                    object.field(#tag)?.str(#name)?;
                    #rt::Encode::encode_fields(payload, &mut object)?;
                    object.end()
                } else {
                    #with_content
                }
            }
        }
        JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => with_content,
        JsonTaggedAttr::Externally => {
            quote! {
                let mut object = writer.object()?;
                #rt::Encode::encode(payload, object.field(#name)?)?;
                object.end()
            }
        }
        JsonTaggedAttr::Implicitly => quote! { #rt::Encode::encode(payload, writer) },
    }
}

/// Generates the decoding of an internally or adjacently tagged variant with
/// the given known cases and fallback case.
fn decode_tagged(
    attrs: &JsonVariantTypeAttrs,
    known: &[&Case],
    fallback: Option<&Case>,
) -> TokenStream {
    let rt = runtime();
    let names = known.iter().map(|case| &case.json_name);
    let arms = known.iter().enumerate().map(|(index, case)| {
        let ident = &case.ident;
        let Some(payload) = &case.payload else {
            return quote! { ::core::option::Option::Some(#index) => ::core::result::Result::Ok(Self::#ident), };
        };
        let content = case.content.as_ref().unwrap_or(&attrs.content);
        let with_content = quote! {
            <#payload as #rt::Decode<'a>>::decode(&mut value.content(#content)?)?
        };
        let decode = if attrs.tagged == JsonTaggedAttr::Internally && case.content.is_none() {
            quote! {
                if <#payload as #rt::Decode<'a>>::IS_RECORD {
                    <#payload as #rt::Decode<'a>>::decode(&mut value.clone())?
                } else {
                    #with_content
                }
            }
        } else {
            with_content
        };
        quote! {
            ::core::option::Option::Some(#index) => ::core::result::Result::Ok(Self::#ident(#decode)),
        }
    });
    let (unknown, invalid) = unmatched(fallback);
    let tag = &attrs.tag;
    quote! {
        let value = reader.clone();
        let name = match reader.tag(#tag)? {
            ::core::result::Result::Ok(name) => name,
            #invalid
        };
        match #rt::json::case(&name, &[#(#names),*]) {
            #(#arms)*
            _ => #unknown,
        }
    }
}

/// Generates the decoding of an externally tagged variant with the given known
/// cases and fallback case.
fn decode_external(known: &[&Case], fallback: Option<&Case>) -> TokenStream {
    let rt = runtime();
    let names = known.iter().map(|case| &case.json_name);
    let arms = known.iter().enumerate().map(|(index, case)| {
        let ident = &case.ident;
        match &case.payload {
            Some(payload) => quote! {
                (::core::option::Option::Some(#index), ::core::option::Option::Some(mut payload)) => {
                    ::core::result::Result::Ok(Self::#ident(
                        <#payload as #rt::Decode<'a>>::decode(&mut payload)?,
                    ))
                }
                (::core::option::Option::Some(#index), ::core::option::Option::None) => {
                    ::core::result::Result::Err(value.error(#rt::DecodeErrorKind::Unexpected(
                        "a map holding the payload of the case",
                    )))
                }
            },
            None => quote! {
                (::core::option::Option::Some(#index), ::core::option::Option::None) => {
                    ::core::result::Result::Ok(Self::#ident)
                }
                (::core::option::Option::Some(#index), ::core::option::Option::Some(_)) => {
                    ::core::result::Result::Err(value.error(#rt::DecodeErrorKind::Unexpected(
                        "a string naming a case without payload",
                    )))
                }
            },
        }
    });
    let (unknown, invalid) = unmatched(fallback);
    quote! {
        let value = reader.clone();
        let (name, payload) = match reader.external()? {
            ::core::result::Result::Ok(#rt::json::External::Name(name)) => {
                (name, ::core::option::Option::None)
            }
            ::core::result::Result::Ok(#rt::json::External::Entry(name, payload)) => {
                (name, ::core::option::Option::Some(payload))
            }
            #invalid
        };
        match (#rt::json::case(&name, &[#(#names),*]), payload) {
            #(#arms)*
            _ => #unknown,
        }
    }
}

/// Generates the decoding of an implicitly tagged variant, which tries the
/// known cases in declaration order and the fallback case last.
fn decode_implicit(known: &[&Case], fallback: Option<&Case>) -> TokenStream {
    let rt = runtime();
    let attempts = known.iter().map(|case| {
        let ident = &case.ident;
        let name = &case.json_name;
        match &case.payload {
            Some(payload) => {
                quote! {
                    if let ::core::result::Result::Ok(payload) =
                        <#payload as #rt::Decode<'a>>::decode(&mut value.clone())
                    {
                        return ::core::result::Result::Ok(Self::#ident(payload));
                    }
                }
            }
            None => {
                quote! {
                    if value.clone().string().is_ok_and(|text| text == #name) {
                        return ::core::result::Result::Ok(Self::#ident);
                    }
                }
            }
        }
    });
    let otherwise = match fallback {
        Some(case) => decode_fallback(case),
        None => {
            quote! {
                ::core::result::Result::Err(value.error(#rt::DecodeErrorKind::NoMatchingCase))
            }
        }
    };
    quote! {
        let value = reader.clone();
        reader.skip()?;
        #(#attempts)*
        #otherwise
    }
}

/// Generates the results for values naming no case and for values that cannot
/// name a case, given as an error named `error`.
///
/// Both decode as the fallback case, if there is one.
fn unmatched(fallback: Option<&Case>) -> (TokenStream, TokenStream) {
    let rt = runtime();
    match fallback {
        Some(case) => {
            let fallback = decode_fallback(case);
            (
                fallback.clone(),
                quote! { ::core::result::Result::Err(_) => return #fallback, },
            )
        }
        None => {
            (
                quote! {
                    ::core::result::Result::Err(value.error(#rt::DecodeErrorKind::UnknownCase))
                },
                quote! {
                    ::core::result::Result::Err(error) => return ::core::result::Result::Err(error),
                },
            )
        }
    }
}

/// Generates the decoding of the entire value as the payload of a fallback
/// case.
fn decode_fallback(case: &Case) -> TokenStream {
    let rt = runtime();
    let ident = &case.ident;
    let payload = case
        .payload
        .as_ref()
        .expect("the JSON attribute check requires fallback cases to have payloads");
    quote! {
        ::core::result::Result::Ok(Self::#ident(
            <#payload as #rt::Decode<'a>>::decode(&mut value.clone())?,
        ))
    }
}
