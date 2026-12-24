//! Generation of structs for records.

use proc_macro2::Ident;
use proc_macro2::TokenStream;
use quote::format_ident;
use quote::quote;
use sidex_attrs_api::stability_of;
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
    /// JSON name followed by its aliases.
    json_names: Vec<String>,
    inline: bool,
}

impl DefGenerator<'_, '_> {
    pub(crate) fn record(&self, record: &ir::RecordTypeDef) -> Result<TokenStream> {
        let rt = runtime();
        let record_attrs = record_type_attrs(self.def)?;
        let fields = record
            .fields
            .iter()
            .map(|field| {
                let rust_attrs = rust_field_attrs(field)?;
                if !rust_attrs.wrappers.is_empty() {
                    return Err(Box::new(Diagnostic::error(format!(
                        "Field `{}` of `{}` uses `#[rust(box)]`, `#[rust(arc)]`, `#[rust(rc)]`, \
                         or `#[rust(wrap)]`, which the `rust-embedded` backend does not support.",
                        field.name.as_str(),
                        self.def.name.as_str()
                    ))));
                }
                let json_attrs = json_field_attrs(field)?;
                let stability = stability_of(&field.typed_attrs)?;
                Ok(Field {
                    ident: rust_ident(rust_attrs.name.as_deref().unwrap_or(field.name.as_str()))?,
                    docs: docs(&stability, "", field.docs.as_ref()),
                    deprecated: deprecated_attr(&stability),
                    ty: self.resolve(&field.typ)?,
                    optional: field.is_optional,
                    json_names: std::iter::once(record_attrs.field_name(field, &json_attrs))
                        .chain(json_attrs.aliases)
                        .collect(),
                    inline: json_attrs.inline,
                })
            })
            .collect::<Result<Vec<_>>>()?;

        let field_definitions = fields.iter().map(|field| {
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
        });

        let mut inline_decodes = Vec::new();
        let mut names = Vec::new();
        let mut construct = Vec::new();
        let mut encode_fields = Vec::new();
        for field in &fields {
            let ident = &field.ident;
            let ty = &field.ty;
            if field.inline {
                let var = format_ident!("__inline_{}", inline_decodes.len());
                inline_decodes.push(quote! {
                    let #var = <#ty as #rt::Decode<'a>>::decode(&mut reader.clone())?;
                });
                construct.push(quote! { #ident: #var, });
                encode_fields.push(quote! {
                    #rt::Encode::encode_fields(&self.#ident, object)?;
                });
                continue;
            }
            let index = names.len();
            let json_names = &field.json_names;
            names.push(quote! { &[#(#json_names),*] });
            let json_name = &field.json_names[0];
            if field.optional {
                construct.push(quote! { #ident: fields.optional(#index)?, });
                encode_fields.push(quote! {
                    if let ::core::option::Option::Some(value) = &self.#ident {
                        #rt::Encode::encode(value, object.field(#json_name)?)?;
                    }
                });
            } else {
                construct.push(quote! { #ident: fields.required(#index)?, });
                encode_fields.push(quote! {
                    #rt::Encode::encode(&self.#ident, object.field(#json_name)?)?;
                });
            }
        }

        let ident = &self.ident;
        let meta = self.meta()?;
        let decl_generics = self.decl_generics();
        let self_ty = self.self_ty();
        let decode_generics = self.decode_generics();
        let encode_generics = self.encode_generics();
        Ok(quote! {
            #meta
            pub struct #ident #decl_generics {
                #(#field_definitions)*
            }

            #[automatically_derived]
            impl #decode_generics #rt::Decode<'a> for #self_ty {
                const IS_RECORD: bool = true;

                fn decode(
                    reader: &mut #rt::json::Reader<'a>,
                ) -> ::core::result::Result<Self, #rt::DecodeError> {
                    #(#inline_decodes)*
                    let fields = reader.record(&[#(#names),*])?;
                    ::core::result::Result::Ok(Self { #(#construct)* })
                }
            }

            #[automatically_derived]
            impl #encode_generics #rt::Encode for #self_ty {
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
                    #(#encode_fields)*
                    ::core::result::Result::Ok(())
                }
            }
        })
    }
}
