//! Lowering of definitions to the Rust types described by the [`model`].
//!
//! [`model`]: crate::model

use proc_macro2::TokenStream;
use quote::quote;
use sidex_attrs_api::Stability;
use sidex_attrs_api::render_doc_prelude;
use sidex_attrs_api::render_group_prelude;
use sidex_attrs_api::stability_of;
use sidex_attrs_json as json_attrs;
use sidex_attrs_json::types::JsonShape;
use sidex_attrs_json::types::JsonType;
use sidex_attrs_rust as rust_attrs;
use sidex_attrs_rust::deprecated_attr;
use sidex_attrs_rust::rust_ident;
use sidex_attrs_rust::rustdoc_text;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::config::OpaqueLowering;
use crate::context::SchemaCtx;
use crate::model::RsCase;
use crate::model::RsField;
use crate::model::RsType;
use crate::model::RsTypeKind;
use crate::model::RsVariant;

/// Lowers a definition of the schema to its Rust type.
pub(crate) fn lower_def<'ir>(ctx: &SchemaCtx, def: &'ir ir::Def) -> Result<RsType<'ir>> {
    let mut rust_attrs = rust_attrs::type_attrs(def)?;
    let opaque_lowering = ctx.bundle_ctx.cfg.opaque_lowering;
    if opaque_lowering == OpaqueLowering::Json {
        // The attributes fit the native types. For instance, `uuid::Uuid`
        // implements `Copy`, but the string replacing it does not.
        rust_attrs = rust_attrs::TypeAttrs::default();
    }
    let mut derives = ctx
        .bundle_ctx
        .cfg
        .derive
        .iter()
        .map(|derive| {
            derive.parse().map_err(|error| {
                Box::new(Diagnostic::error(format!(
                    "Invalid trait `{derive}` to derive: {error}."
                )))
            })
        })
        .collect::<Result<Vec<TokenStream>>>()?;
    derives.append(&mut rust_attrs.derives);
    if matches!(
        def.kind,
        ir::DefKind::TypeAlias(_) | ir::DefKind::OpaqueType(_)
    ) {
        // Both become type aliases, which cannot derive traits.
        derives.clear();
    }
    let outer_attrs = &rust_attrs.attrs;
    let stability = stability_of(&def.typed_attrs)?;
    let deprecated = deprecated_attr(&stability);

    let kind = match &def.kind {
        ir::DefKind::WrapperType(wrapper) => {
            RsTypeKind::Wrapper(ctx.resolve_type(def, &wrapper.wrapped)?)
        }
        ir::DefKind::TypeAlias(alias) => RsTypeKind::Alias(ctx.resolve_type(def, &alias.aliased)?),
        ir::DefKind::OpaqueType(_) => {
            RsTypeKind::Alias(match (opaque_lowering, rust_attrs.typ) {
                (OpaqueLowering::Json, _) => json_shape_type(def)?,
                (OpaqueLowering::Native, Some(typ)) => typ,
                (OpaqueLowering::Native, None) => {
                    return Err(Box::new(
                        Diagnostic::error(format!(
                            "The opaque type `{}` needs a Rust type.",
                            def.name.as_str()
                        ))
                        .with_span(def.span.clone())
                        .with_help("Add `#[rust(type = \"...\")]`."),
                    ));
                }
            })
        }
        ir::DefKind::RecordType(record) => RsTypeKind::Record(lower_fields(ctx, def, record)?),
        ir::DefKind::VariantType(variant) => RsTypeKind::Variant(lower_variant(ctx, def, variant)?),
    };
    Ok(RsType {
        def,
        ident: rust_ident(def.name.as_str())?,
        vars: def
            .vars
            .iter()
            .map(|var| rust_ident(var.name.as_str()))
            .collect::<Result<_>>()?,
        docs: format!(
            "{}{}{}",
            render_doc_prelude(&stability),
            render_group_prelude(ctx.bundle_ctx.unit, def),
            rustdoc_text(def.docs.as_deref().unwrap_or_default())
        ),
        stability,
        attrs: quote! {
            #(#[derive(#derives)])*
            #(#[#outer_attrs])*
            #deprecated
        },
        derives,
        kind,
    })
}

/// Lowers the fields of the record `def`.
fn lower_fields<'ir>(
    ctx: &SchemaCtx,
    def: &ir::Def,
    record: &'ir ir::RecordTypeDef,
) -> Result<Vec<RsField<'ir>>> {
    let record_attrs = json_attrs::record_type_attrs(def)?;
    record
        .fields
        .iter()
        .map(|field| {
            let rust_attrs = rust_attrs::field_attrs(field)?;
            let json_attrs = json_attrs::field_attrs(field)?;
            let stability = stability_of(&field.typed_attrs)?;
            let inner_ty = rust_attrs.wrappers.iter().fold(
                ctx.resolve_type(def, &field.typ)?,
                |ty, wrapper| quote! { #wrapper < #ty > },
            );
            Ok(RsField {
                def: field,
                ident: rust_ident(rust_attrs.name.as_deref().unwrap_or(field.name.as_str()))?,
                docs: docs(&stability, field.docs.as_ref()),
                stability,
                visibility: rust_attrs.visibility,
                json_name: record_attrs.field_name(field, &json_attrs),
                json_attrs,
                ty: if field.is_optional {
                    quote! { ::std::option::Option< #inner_ty > }
                } else {
                    inner_ty.clone()
                },
                inner_ty,
            })
        })
        .collect()
}

/// Lowers the variant `def`.
fn lower_variant<'ir>(
    ctx: &SchemaCtx,
    def: &ir::Def,
    variant: &'ir ir::VariantTypeDef,
) -> Result<RsVariant<'ir>> {
    let variant_attrs = json_attrs::variant_type_attrs(def)?;
    let cases = variant
        .variants
        .iter()
        .map(|case| {
            let json_attrs = json_attrs::variant_attrs(case)?;
            let stability = stability_of(&case.typed_attrs)?;
            Ok(RsCase {
                def: case,
                ident: rust_ident(case.name.as_str())?,
                docs: docs(&stability, case.docs.as_ref()),
                stability,
                json_name: variant_attrs.variant_name(case, &json_attrs),
                json_attrs,
                payload: case
                    .typ
                    .as_ref()
                    .map(|typ| ctx.resolve_type(def, typ))
                    .transpose()?,
            })
        })
        .collect::<Result<_>>()?;
    Ok(RsVariant {
        json_attrs: variant_attrs,
        cases,
    })
}

/// Documentation of a field or case.
fn docs(stability: &Stability, docs: Option<&ir::Docs>) -> String {
    render_doc_prelude(stability)
        + &rustdoc_text(docs.map(|docs| docs.as_str()).unwrap_or_default())
}

/// Generates the Rust type for the JSON types that the opaque type `def`
/// declares.
fn json_shape_type(def: &ir::Def) -> Result<TokenStream> {
    let shape = json_attrs::opaque_type_attrs(def)?
        .typ
        .map_or(JsonShape::Other, |typ| typ.classify());
    Ok(match shape {
        JsonShape::Single(typ) => json_type(typ),
        JsonShape::NullableSingle(typ) => {
            let inner = json_type(typ);
            quote! { ::std::option::Option<#inner> }
        }
        JsonShape::Other => quote! { ::sidex::types::JsonValue },
    })
}

/// Generates the Rust type for a JSON type.
fn json_type(typ: JsonType) -> TokenStream {
    match typ {
        JsonType::String => quote! { ::sidex::types::Str },
        JsonType::Number => quote! { f64 },
        JsonType::Boolean => quote! { bool },
        JsonType::Array => quote! { ::sidex::types::Seq<::sidex::types::JsonValue> },
        JsonType::Object => {
            quote! { ::sidex::types::Map<::sidex::types::Str, ::sidex::types::JsonValue> }
        }
        JsonType::Null | JsonType::Any => quote! { ::sidex::types::JsonValue },
    }
}
