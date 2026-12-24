//! Generation of structs for records.

use proc_macro2::Ident;
use proc_macro2::TokenStream;
use quote::format_ident;
use quote::quote;
use sidex_attrs_api::stability_of;
use sidex_attrs_json::JsonRecordTypeAttrs;
use sidex_attrs_json::field_attrs as json_field_attrs;
use sidex_attrs_json::record_type_attrs;
use sidex_attrs_rust::deprecated_attr;
use sidex_attrs_rust::field_attrs as rust_field_attrs;
use sidex_attrs_rust::rust_ident;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use super::DefGenerator;
use super::docs;
use crate::context::runtime;

/// Field of a record.
struct Field {
    ident: Ident,
    docs: TokenStream,
    deprecated: TokenStream,
    ty: TokenStream,
    optional: bool,
    json_name: String,
    /// Other JSON names that decoding accepts.
    aliases: Vec<String>,
    inline: bool,
}

impl DefGenerator<'_, '_> {
    /// Generates the struct for a record and its implementations.
    pub(crate) fn record(&self, record: &ir::RecordTypeDef) -> Result<TokenStream> {
        let attrs = record_type_attrs(self.def)?;
        let fields = record.fields.iter();
        let fields = fields
            .map(|field| self.field(&attrs, field))
            .collect::<Result<Vec<_>>>()?;
        let definitions = fields.iter().map(field_definition);
        let decode = self.decode_record(&fields);
        let encode = self.encode_record(&fields);
        let ident = &self.ident;
        let meta = self.meta()?;
        let decl_generics = self.decl_generics();
        Ok(quote! {
            #meta
            pub struct #ident #decl_generics {
                #(#definitions)*
            }

            #decode
            #encode
        })
    }

    /// Collects what the generated code needs to know about a field.
    fn field(&self, record_attrs: &JsonRecordTypeAttrs, field: &ir::Field) -> Result<Field> {
        let rust_attrs = rust_field_attrs(field)?;
        if !rust_attrs.wrappers.is_empty() {
            return Err(Box::new(
                Diagnostic::error(format!(
                    "Field `{}` of `{}` uses `#[rust(box)]`, `#[rust(arc)]`, `#[rust(rc)]`, or \
                     `#[rust(wrap)]`, which the `rust-embedded` backend does not support.",
                    field.name.as_str(),
                    self.def.name.as_str()
                ))
                .with_span(field.span.clone()),
            ));
        }
        let json_attrs = json_field_attrs(field)?;
        let stability = stability_of(&field.typed_attrs)?;
        Ok(Field {
            ident: rust_ident(rust_attrs.name.as_deref().unwrap_or(field.name.as_str()))?,
            docs: docs(&stability, "", field.docs.as_ref()),
            deprecated: deprecated_attr(&stability),
            ty: self.resolve(&field.typ)?,
            optional: field.is_optional,
            json_name: record_attrs.field_name(field, &json_attrs),
            aliases: json_attrs.aliases,
            inline: json_attrs.inline,
        })
    }

    /// Generates the implementation of `Decode`.
    ///
    /// Inline fields decode from a copy of the reader, so that they see the
    /// same object as the record itself.
    fn decode_record(&self, fields: &[Field]) -> TokenStream {
        let rt = runtime();
        let mut inline = Vec::new();
        let mut names = Vec::new();
        let mut construct = Vec::new();
        for field in fields {
            let Field { ident, ty, .. } = field;
            if field.inline {
                let var = format_ident!("__inline_{}", inline.len());
                inline.push(quote! {
                    let #var = <#ty as #rt::Decode<'a>>::decode(&mut reader.clone())?;
                });
                construct.push(quote! { #ident: #var, });
                continue;
            }
            let method = if field.optional {
                quote! { optional }
            } else {
                quote! { required }
            };
            let index = names.len();
            construct.push(quote! { #ident: fields.#method(#index)?, });
            let Field {
                json_name, aliases, ..
            } = field;
            names.push(quote! { &[#json_name #(, #aliases)*] });
        }
        let self_ty = self.self_ty();
        let generics = self.decode_generics();
        quote! {
            #[automatically_derived]
            impl #generics #rt::Decode<'a> for #self_ty {
                const IS_RECORD: bool = true;

                fn decode(
                    reader: &mut #rt::json::Reader<'a>,
                ) -> ::core::result::Result<Self, #rt::DecodeError> {
                    #(#inline)*
                    let fields = reader.record(&[#(#names),*])?;
                    ::core::result::Result::Ok(Self { #(#construct)* })
                }
            }
        }
    }

    /// Generates the implementation of `Encode`.
    fn encode_record(&self, fields: &[Field]) -> TokenStream {
        let rt = runtime();
        let fields = fields.iter().map(|field| {
            let Field {
                ident, json_name, ..
            } = field;
            if field.inline {
                quote! { #rt::Encode::encode_fields(&self.#ident, object)?; }
            } else if field.optional {
                quote! {
                    if let ::core::option::Option::Some(value) = &self.#ident {
                        #rt::Encode::encode(value, object.field(#json_name)?)?;
                    }
                }
            } else {
                quote! { #rt::Encode::encode(&self.#ident, object.field(#json_name)?)?; }
            }
        });
        let self_ty = self.self_ty();
        let generics = self.encode_generics();
        quote! {
            #[automatically_derived]
            impl #generics #rt::Encode for #self_ty {
                fn encode(
                    &self,
                    writer: &mut #rt::json::Writer<'_>,
                ) -> ::core::result::Result<(), #rt::EncodeError> {
                    let mut object = writer.object()?;
                    #rt::Encode::encode_fields(self, &mut object)?;
                    object.end()
                }

                fn is_record(&self) -> bool {
                    true
                }

                fn encode_fields(
                    &self,
                    object: &mut #rt::json::ObjectWriter<'_, '_>,
                ) -> ::core::result::Result<(), #rt::EncodeError> {
                    #(#fields)*
                    ::core::result::Result::Ok(())
                }
            }
        }
    }
}

/// Generates the field of the struct.
fn field_definition(field: &Field) -> TokenStream {
    let Field {
        ident,
        docs,
        deprecated,
        ty,
        ..
    } = field;
    let ty = if field.optional {
        quote! { ::core::option::Option<#ty> }
    } else {
        quote! { #ty }
    };
    quote! {
        #docs
        #deprecated
        pub #ident: #ty,
    }
}
