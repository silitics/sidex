//! Plugin for functions enforcing `#[validate(...)]` rules.
//!
//! For types with rules, the plugin adds members to the constant accompanying
//! the type:
//!
//! - `User.validate(value)` checks all rules of a record or wrapper.
//! - `User.fields.email.validate(value)` checks the rules of a single field.
//! - `UserId.tryNew(value)` creates a wrapper from a valid value.
//!
//! The functions return a `ValidationReport` of the package `@sidex/validate`.
//! Its paths and codes are the same as those reported by the Rust runtime.

mod lower;

use sidex_attrs_json::field_attrs;
use sidex_attrs_json::record_type_attrs;
use sidex_attrs_validate::rules;
use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use self::lower::Field;
use self::lower::Fields;
use self::lower::Subject;
use self::lower::ValueKind;
use self::lower::lower_rules;
use super::Plugin;
use crate::context::SchemaCtx;
use crate::context::type_params;
use crate::type_expr::string_literal;

/// The plugin `validate`.
pub struct Validate;

impl Plugin for Validate {
    fn visit_schema(&self, _: &SchemaCtx) -> Result<Code> {
        Ok(quote!(
            r#"
            import * as __validate from "@@sidex/validate";
            "#
        ))
    }

    fn visit_def(&self, _: &SchemaCtx, _: &ir::Def) -> Result<Code> {
        Ok(Code::new())
    }

    fn visit_def_value(&self, ctx: &SchemaCtx, def: &ir::Def) -> Result<Code> {
        match &def.kind {
            ir::DefKind::RecordType(record) => record_members(ctx, def, record),
            ir::DefKind::WrapperType(wrapper) => wrapper_members(ctx, def, wrapper),
            ir::DefKind::OpaqueType(_) => opaque_comment(def),
            ir::DefKind::TypeAlias(_) | ir::DefKind::VariantType(_) => Ok(Code::new()),
        }
    }
}

/// Generates `validate` and `fields` for a record.
fn record_members(ctx: &SchemaCtx, def: &ir::Def, record: &ir::RecordTypeDef) -> Result<Code> {
    let unit = ctx.bundle_ctx.unit;
    let vars = type_params(def);
    let attrs = record_type_attrs(def)?;
    let mut fields = Fields::new();
    let mut field_steps = Vec::new();
    let mut field_validators = Vec::new();
    for field in &record.fields {
        let json_name = attrs.field_name(field, &field_attrs(field)?);
        let kind = ValueKind::of(unit, &field.typ);
        let key = string_literal(&json_name);
        let is_number = matches!(kind, ValueKind::Number);
        fields.insert(
            field.name.as_str().to_owned(),
            Field {
                json_name,
                is_number,
            },
        );

        let rules = rules(&field.typed_attrs)?;
        if rules.is_empty() {
            continue;
        }
        let value_type = ctx.resolve_type(def, &field.typ);
        let value_steps = lower_rules(
            &rules,
            &Subject {
                value: "__value",
                path: "__path",
                kind: &kind,
            },
        )?;
        field_validators.push(quote!(
            r#"
            @key: {
                validate@vars(__value: @value_type, __path: __validate.Path = __validate.Path.root()): __validate.ValidationReport {
                    const __report = __validate.ValidationReport.ok();
                    @value_steps
                    return __report;
                },
            },
            "#
        ));

        let member_steps = lower_rules(
            &rules,
            &Subject {
                value: &format!("__instance[{key}]"),
                path: "__field_path",
                kind: &kind,
            },
        )?;
        let condition = if field.is_optional {
            quote!("if (__instance[@key] !== undefined && __instance[@key] !== null) ")
        } else {
            Code::new()
        };
        field_steps.push(quote!(
            r#"
            @condition{
                const __field_path = __path.field(@key);
                @member_steps
            }
            "#
        ));
    }

    let rules = rules(&def.typed_attrs)?;
    if rules.is_empty() && field_steps.is_empty() {
        return Ok(Code::new());
    }
    let record_steps = lower_rules(
        &rules,
        &Subject {
            value: "__instance",
            path: "__path",
            kind: &ValueKind::Record(fields),
        },
    )?;
    let name = def.name.as_str();
    Ok(quote!(
        r#"
            validate@vars(__instance: @name@vars, __path: __validate.Path = __validate.Path.root()): __validate.ValidationReport {
                const __report = __validate.ValidationReport.ok();
                @(@field_steps)*
                @record_steps
                return __report;
            },
            fields: {
                @(@field_validators)*
            },
        "#
    ))
}

/// Generates `validate` and `tryNew` for a wrapper.
fn wrapper_members(ctx: &SchemaCtx, def: &ir::Def, wrapper: &ir::WrapperTypeDef) -> Result<Code> {
    let rules = rules(&def.typed_attrs)?;
    if rules.is_empty() {
        return Ok(Code::new());
    }
    let steps = lower_rules(
        &rules,
        &Subject {
            value: "__value",
            path: "__path",
            kind: &ValueKind::of(ctx.bundle_ctx.unit, &wrapper.wrapped),
        },
    )?;
    let name = def.name.as_str();
    let vars = type_params(def);
    let wrapped = ctx.resolve_type(def, &wrapper.wrapped);
    Ok(quote!(
        r#"
            validate@vars(__value: @name@vars, __path: __validate.Path = __validate.Path.root()): __validate.ValidationReport {
                const __report = __validate.ValidationReport.ok();
                @steps
                return __report;
            },
            tryNew@vars(__value: @wrapped): { ok: true, value: @name@vars } | { ok: false, report: __validate.ValidationReport } {
                const __path = __validate.Path.root();
                const __report = __validate.ValidationReport.ok();
                @steps
                if (__report.isOk()) {
                    return { ok: true, value: __value as unknown as @name@vars };
                }
                return { ok: false, report: __report };
            },
        "#
    ))
}

/// Generates a comment for the rules of an opaque type, which no backend
/// enforces.
fn opaque_comment(def: &ir::Def) -> Result<Code> {
    let rules = rules(&def.typed_attrs)?;
    if rules.is_empty() {
        return Ok(Code::new());
    }
    let name = def.name.as_str();
    let rules = rules
        .iter()
        .map(|rule| format!("//   `{}`", rule.source))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(Code::from(format!(
        "// `{name}` carries `#[validate(...)]` rules retained as metadata.\n\
         // Wrap the type in `wrapper` to get an enforced `tryNew`.\n\
         {rules}\n"
    )))
}
