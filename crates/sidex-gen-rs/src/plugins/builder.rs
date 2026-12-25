//! Plugin generating constructors and setters for records.
//!
//! The constructor `new` takes the required fields. Optional fields and fields
//! with the attribute `#[default]` start out with their default value.

use proc_macro2::TokenStream;
use quote::format_ident;
use quote::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;
use syn::ext::IdentExt;

use super::Plugin;
use crate::context::SchemaCtx;
use crate::model::RsField;
use crate::model::RsType;
use crate::model::RsTypeKind;

/// The `builder` plugin.
pub struct Builder;

impl Plugin for Builder {
    fn visit_def(&self, ctx: &SchemaCtx, ty: &RsType) -> Result<TokenStream> {
        let RsTypeKind::Record(fields) = &ty.kind else {
            return Ok(TokenStream::new());
        };
        let (required, defaulted): (Vec<_>, Vec<_>) =
            fields.iter().partition(|field| !has_default(field.def));
        let required = required
            .into_iter()
            .map(|field| (field, Argument::new(ctx, field)))
            .collect::<Vec<_>>();
        let args = required.iter().map(|(RsField { ident, .. }, arg)| {
            let ty = &arg.ty;
            quote! { #ident: #ty }
        });
        let init_required = required.iter().map(|(RsField { ident, .. }, arg)| {
            let value = &arg.value;
            quote! { #ident: #value }
        });
        let init_defaulted = defaulted.iter().map(|RsField { ident, .. }| {
            quote! { #ident: ::std::default::Default::default() }
        });
        let init = init_required.chain(init_defaulted);
        let setters = fields.iter().map(|field| setters(ctx, field));

        // The default values of generic fields depend on the type arguments.
        let defaulted_types = defaulted
            .iter()
            .filter(|field| !field.def.is_optional && field.def.typ.has_type_vars())
            .map(|field| &field.ty)
            .collect::<Vec<_>>();
        let bounds = (!defaulted_types.is_empty()).then(|| {
            quote! { where #(#defaulted_types: ::std::default::Default),* }
        });

        let RsType { ident, vars, .. } = ty;
        let params = (!vars.is_empty()).then(|| quote! { <#(#vars),*> });
        let docs = format!("Creates a new [`{}`].", ident.unraw());
        let has_default_impl = required.is_empty() && !ty.derives("Default");
        let default_impl = has_default_impl.then(|| {
            quote! {
                impl <#(#vars,)*> ::std::default::Default for #ident <#(#vars,)*> #bounds {
                    fn default() -> Self {
                        Self::new()
                    }
                }
            }
        });
        Ok(quote! {
            impl #params #ident #params {
                #[doc = #docs]
                pub fn new(#(#args),*) -> Self #bounds {
                    Self {
                        #(#init),*
                    }
                }

                #(#setters)*
            }

            #default_impl
        })
    }
}

/// Argument of a constructor or setter that provides the value of a field.
struct Argument {
    /// Type of the parameter.
    ty: TokenStream,
    /// Expression converting the argument to the type of the field.
    value: TokenStream,
}

impl Argument {
    /// Creates the argument for `field`, which is named like the field.
    ///
    /// Strings and bytes accept anything convertible into them, for instance,
    /// `&str` for strings. Other arguments have the type of the field, so that
    /// the types of expressions such as `iter.collect()` can be inferred.
    fn new(ctx: &SchemaCtx, field: &RsField) -> Self {
        let RsField { ident, ty, .. } = field;
        let unit = ctx.bundle_ctx.unit;
        let builtin = unit
            .type_def(&field.def.typ)
            .and_then(|def| unit.builtin(def));
        let is_text = matches!(builtin, Some(ir::Builtin::String | ir::Builtin::Bytes));
        if is_text && !field.def.is_optional {
            Self {
                ty: quote! { impl ::std::convert::Into<#ty> },
                value: quote! { #ident.into() },
            }
        } else {
            Self {
                ty: quote! { #ty },
                value: quote! { #ident },
            }
        }
    }
}

/// Whether the constructor initializes the field with its default value.
fn has_default(field: &ir::Field) -> bool {
    field.is_optional
        || field
            .attrs
            .iter()
            .any(|attr| matches!(&attr.kind, ir::AttrKind::Path(path) if path == "default"))
}

/// Generates the setters of a field.
fn setters(ctx: &SchemaCtx, field: &RsField) -> TokenStream {
    let RsField {
        ident, visibility, ..
    } = field;
    let Argument { ty, value } = Argument::new(ctx, field);
    let docs = format!("Sets the value of `{}`.", ident.unraw());
    let set = format_ident!("set_{}", ident);
    let with = format_ident!("with_{}", ident);
    quote! {
        #[doc = #docs]
        #visibility fn #set(&mut self, #ident: #ty) -> &mut Self {
            self.#ident = #value;
            self
        }
        #[doc = #docs]
        #visibility fn #with(mut self, #ident: #ty) -> Self {
            self.#ident = #value;
            self
        }
    }
}
