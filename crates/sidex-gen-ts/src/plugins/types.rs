//! Plugin for types and their structural checks.
//!
//! The types describe the JSON representation. Wrappers and opaque types are
//! nominal, which prevents mixing them up with values of the wrapped type.

use sidex_attrs_api::render_group_prelude;
use sidex_attrs_api::stability_of;
use sidex_attrs_json::field_attrs;
use sidex_attrs_json::opaque_type_attrs;
use sidex_attrs_json::record_type_attrs;
use sidex_attrs_json::types::JsonType;
use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use super::Plugin;
use crate::check;
use crate::context::BundleCtx;
use crate::context::SchemaCtx;
use crate::context::type_params;
use crate::jsdoc;
use crate::type_expr::TypeExpr;
use crate::type_expr::string_literal;
use crate::type_expr::ts_ident;
use crate::variant::VariantTypes;

/// The plugin `types`, which is always active.
pub struct Types;

impl Plugin for Types {
    fn visit_bundle(&self, ctx: &BundleCtx) -> Result<Code> {
        let exports = ctx
            .sorted_schemas()
            .into_iter()
            .map(|schema| {
                let name = schema.name.as_str();
                let path = string_literal(&format!("./{name}"));
                quote!("export * as @name from @path;")
            })
            .collect::<Vec<_>>();
        Ok(quote!("@(@exports)*"))
    }

    fn visit_schema(&self, ctx: &SchemaCtx) -> Result<Code> {
        let import = |alias: String, path: &str| {
            let path = string_literal(path);
            quote!("import * as @alias from @path;")
        };
        let schemas = ctx
            .bundle_ctx
            .sorted_schemas()
            .into_iter()
            .map(|schema| {
                import(
                    format!("__schema_{}", schema.name),
                    &format!("./{}", schema.name),
                )
            })
            .collect::<Vec<_>>();
        let bundles = ctx
            .bundle_ctx
            .cfg
            .external
            .iter()
            .map(|(name, path)| import(format!("__bundle_{name}"), path))
            .collect::<Vec<_>>();
        Ok(quote!(
            r#"
            import * as __sidex_types from "@@sidex/types";
            @(@schemas)*
            @(@bundles)*
            "#
        ))
    }

    fn visit_def(&self, ctx: &SchemaCtx, def: &ir::Def) -> Result<Code> {
        let typ = match &def.kind {
            ir::DefKind::TypeAlias(alias) => ctx.resolve_type(def, &alias.aliased),
            ir::DefKind::OpaqueType(_) => opaque_type(ctx, def)?,
            ir::DefKind::RecordType(record) => record_type(ctx, def, record)?,
            ir::DefKind::VariantType(variant) => {
                let types = VariantTypes::new(ctx, def, variant)?;
                TypeExpr::union(types.cases.into_iter().chain(types.fallback))
            }
            ir::DefKind::WrapperType(wrapper) => {
                nominal(ctx, def, ctx.resolve_type(def, &wrapper.wrapped))
            }
        };
        let docs = format!(
            "{}{}",
            render_group_prelude(ctx.bundle_ctx.unit, def),
            def.docs.as_deref().unwrap_or_default()
        );
        let jsdoc = jsdoc::render(&docs, &stability_of(&def.typed_attrs)?);
        let name = ts_ident(def.name.as_str());
        let vars = type_params(def);
        Ok(quote!("@jsdoc export type @name@vars = @typ;"))
    }

    fn visit_def_value(&self, ctx: &SchemaCtx, def: &ir::Def) -> Result<Code> {
        check::generate(ctx, def)
    }
}

/// Generates the type of an opaque definition from its JSON type.
fn opaque_type(ctx: &SchemaCtx, def: &ir::Def) -> Result<TypeExpr> {
    match opaque_type_attrs(def)?.typ {
        Some(union) if !union.types.iter().eq([&JsonType::Any]) => {
            let typ = TypeExpr::union(union.types.into_iter().map(TypeExpr::from));
            Ok(nominal(ctx, def, typ))
        }
        // A nominal type based on `unknown` narrows to `never`.
        _ => Ok(TypeExpr::unknown()),
    }
}

/// Generates a type that is distinct from `typ` and all other nominal types.
fn nominal(ctx: &SchemaCtx, def: &ir::Def, typ: TypeExpr) -> TypeExpr {
    let path = string_literal(&ctx.bundle_ctx.unit.def_path(def).to_string());
    TypeExpr(quote!("__sidex_types.Nominal<@typ, @path>"))
}

/// Generates an object type, intersected with the types of inline fields.
fn record_type(ctx: &SchemaCtx, def: &ir::Def, record: &ir::RecordTypeDef) -> Result<TypeExpr> {
    if record.fields.is_empty() {
        return Ok(TypeExpr::from(JsonType::Object));
    }
    let attrs = record_type_attrs(def)?;
    let mut members = Vec::new();
    let mut inline = Vec::new();
    for field in &record.fields {
        let field_attrs = field_attrs(field)?;
        let typ = ctx.resolve_type(def, &field.typ);
        if field_attrs.inline {
            inline.push(typ);
            continue;
        }
        let docs = field.docs.as_deref().unwrap_or_default();
        let jsdoc = jsdoc::render(docs, &stability_of(&field.typed_attrs)?);
        let name = string_literal(&attrs.field_name(field, &field_attrs));
        let optional = if field.is_optional { "?" } else { "" };
        members.push(quote!("@jsdoc@name@optional: @typ"));
    }
    let own = TypeExpr(quote!("{ @(@members), + }"));
    if inline.is_empty() {
        Ok(own)
    } else {
        inline.insert(0, own);
        Ok(TypeExpr::intersection(inline))
    }
}
