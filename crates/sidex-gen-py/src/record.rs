//! Generation of models for records and of the fields of all models.

use sidex_attrs_json::JsonRecordTypeAttrs;
use sidex_attrs_json::field_attrs;
use sidex_attrs_json::record_type_attrs;
use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::context::SchemaCtx;
use crate::syntax::attr_name;
use crate::syntax::doc_text;
use crate::syntax::docstring;
use crate::syntax::generic_base;
use crate::syntax::string_literal;
use crate::syntax::type_vars;

/// Generates the model for the record `def`.
pub(crate) fn generate(ctx: &SchemaCtx, def: &ir::Def, record: &ir::RecordTypeDef) -> Result<Code> {
    let name = def.name.as_str();
    let generic_base = generic_base(&type_vars(def));
    let docstring = docstring(ctx.unit, def)?;
    let attrs = record_type_attrs(def)?;
    let fields = record
        .fields
        .iter()
        .map(|field| {
            let name = attr_name(field.name.as_str());
            let typ = ctx.resolve_type(def, &field.typ);
            record_field(field, &attrs, &name, &typ)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(quote!(
        r#"


        class @name(_sidex.Model@generic_base):
            @(@docstring)*
            model_config = pydantic.ConfigDict(populate_by_name=True, serialize_by_alias=True, defer_build=True)

            @(@fields)*
        "#
    ))
}

/// Generates the attribute `name` of type `typ` for a field of a record with the
/// attributes `record_attrs`.
pub(crate) fn record_field(
    field: &ir::Field,
    record_attrs: &JsonRecordTypeAttrs,
    name: &str,
    typ: &str,
) -> Result<Code> {
    let attrs = field_attrs(field)?;
    let json_name = record_attrs.field_name(field, &attrs);
    let docs = doc_text(
        &field.typed_attrs,
        field.docs.as_deref().unwrap_or_default(),
    )?;

    let mut args = Vec::new();
    if field.is_optional {
        args.push("default=None".to_owned());
    }
    if !docs.is_empty() {
        args.push(format!("description={}", string_literal(&docs)));
    }
    if !attrs.aliases.is_empty() {
        let choices = std::iter::once(&json_name)
            .chain(&attrs.aliases)
            .map(|name| string_literal(name))
            .collect::<Vec<_>>();
        args.push(format!(
            "validation_alias=pydantic.AliasChoices({})",
            choices.join(", ")
        ));
    } else if name != json_name {
        args.push(validation_alias(&json_name));
    }
    if name != json_name {
        args.push(serialization_alias(&json_name));
    }

    let typ = if field.is_optional {
        format!("{typ} | None")
    } else {
        typ.to_owned()
    };
    let args = args.join(", ");
    Ok(if attrs.inline {
        quote!("@name: @typ = _sidex.inline(@args)")
    } else if args.is_empty() {
        quote!("@name: @typ")
    } else {
        quote!("@name: @typ = pydantic.Field(@args)")
    })
}

/// Generates an undocumented attribute `name` of type `typ` and an optional
/// default value for the JSON field `json_name`.
pub(crate) fn plain_field(name: &str, json_name: &str, typ: &str, default: Option<&str>) -> Code {
    if name == json_name {
        return match default {
            Some(default) => quote!("@name: @typ = @default"),
            None => quote!("@name: @typ"),
        };
    }
    let args = default
        .map(str::to_owned)
        .into_iter()
        .chain([validation_alias(json_name), serialization_alias(json_name)])
        .collect::<Vec<_>>()
        .join(", ");
    quote!("@name: @typ = pydantic.Field(@args)")
}

fn validation_alias(json_name: &str) -> String {
    format!("validation_alias={}", string_literal(json_name))
}

fn serialization_alias(json_name: &str) -> String {
    format!("serialization_alias={}", string_literal(json_name))
}
