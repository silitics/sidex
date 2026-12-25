//! Generation of models for records and of the fields of all models.

use std::collections::BTreeSet;

use sidex_attrs_json::JsonRecordTypeAttrs;
use sidex_attrs_json::field_attrs;
use sidex_attrs_json::json_keys;
use sidex_attrs_json::record_type_attrs;
use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::context::SchemaCtx;
use crate::syntax::AttrNames;
use crate::syntax::def_name;
use crate::syntax::doc_text;
use crate::syntax::docstring;
use crate::syntax::generic_base;
use crate::syntax::string_literal;
use crate::syntax::type_vars;

/// Generates the model for the record `def`.
pub(crate) fn generate(ctx: &SchemaCtx, def: &ir::Def, record: &ir::RecordTypeDef) -> Result<Code> {
    let name = def_name(def);
    let generic_base = generic_base(&type_vars(def));
    let docstring = docstring(ctx.unit, def)?;
    let attrs = record_type_attrs(def)?;
    let fields = record
        .fields
        .iter()
        .zip(attr_names(ctx, def, record)?)
        .map(|(field, name)| {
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

/// The names of the attributes for the fields of the record `def`.
pub(crate) fn attr_names(
    ctx: &SchemaCtx,
    def: &ir::Def,
    record: &ir::RecordTypeDef,
) -> Result<Vec<String>> {
    let mut names = ctx.for_def(def).attr_names(&[]);
    allocate_names(ctx, def, record, &mut names)
}

/// Allocates the names of the attributes for the fields of the record `def`.
///
/// Models also accept attribute names as keys of JSON objects. So attributes without a
/// key of their own in every object must not have the name of a key that another field
/// reads.
pub(crate) fn allocate_names(
    ctx: &SchemaCtx,
    def: &ir::Def,
    record: &ir::RecordTypeDef,
    names: &mut AttrNames,
) -> Result<Vec<String>> {
    let keys = json_keys(ctx.unit, def, record)?;
    let allocate = |(idx, field): (usize, &ir::Field)| {
        let mut other_keys = BTreeSet::new();
        if field.is_optional || field_attrs(field)?.inline {
            let others = keys.iter().enumerate().filter(|(other, _)| *other != idx);
            other_keys.extend(others.flat_map(|(_, keys)| keys).map(String::as_str));
        }
        Ok(names.allocate_avoiding(field.name.as_str(), &other_keys))
    };
    record.fields.iter().enumerate().map(allocate).collect()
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
    } else if name != json_name && !attrs.inline {
        args.push(validation_alias(&json_name));
    }
    if name != json_name && !attrs.inline {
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

/// Generates an attribute `name` for a payload whose type `typ` is a type variable.
///
/// If the type argument is a record, its fields are next to the tag, and otherwise the
/// payload is in the JSON field `json_name`.
pub(crate) fn payload_field(name: &str, json_name: &str, typ: &str) -> Code {
    let args = if name == json_name {
        String::new()
    } else {
        [validation_alias(json_name), serialization_alias(json_name)].join(", ")
    };
    quote!("@name: @typ = _sidex.payload(@args)")
}

fn validation_alias(json_name: &str) -> String {
    format!("validation_alias={}", string_literal(json_name))
}

fn serialization_alias(json_name: &str) -> String {
    format!("serialization_alias={}", string_literal(json_name))
}
