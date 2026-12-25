//! Generation of structural checks for incoming JSON.
//!
//! The checks are expressions of type `__sidex_types.Check`, which the runtime
//! package `@sidex/types` evaluates. They do not depend on the configured mapping
//! of types, because its TypeScript types do not exist at runtime.

use sidex_attrs_json::JsonTaggedAttr;
use sidex_attrs_json::field_attrs;
use sidex_attrs_json::opaque_type_attrs;
use sidex_attrs_json::record_type_attrs;
use sidex_attrs_json::types::JsonType;
use sidex_attrs_json::variant_attrs;
use sidex_attrs_json::variant_type_attrs;
use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::context::SchemaCtx;
use crate::context::type_params;
use crate::type_expr::TypeExpr;
use crate::type_expr::string_literal;
use crate::type_expr::ts_ident;
use crate::variant::Payload;
use crate::variant::VariantTypes;
use crate::variant::fallback_payload;

/// Generates the members `checker`, `is`, `check`, and `isKnown` for `def`.
pub fn generate(ctx: &SchemaCtx, def: &ir::Def) -> Result<Code> {
    let name = ts_ident(def.name.as_str());
    let check = def_check(ctx, def)?;
    let is_known = is_known(ctx, def)?;
    if def.vars.is_empty() {
        return Ok(quote!(
            r#"
            ...__sidex_types.checker<@name>((): __sidex_types.Check => @check),
            @is_known
        "#
        ));
    }
    let vars = type_params(def);
    let params = checker_params(def);
    let args = def
        .vars
        .iter()
        .map(|var| Code::from(checker_param(var)))
        .collect::<Vec<_>>();
    Ok(quote!(
        r#"
        checker@vars(@(@params), +): __sidex_types.Checker<@name@vars> {
            return __sidex_types.checker(() => @check);
        },
        is@vars(value: unknown, @(@params), +): value is @name@vars {
            return @name.checker(@(@args), +).is(value);
        },
        check@vars(value: unknown, @(@params), +): __sidex_types.CheckReport {
            return @name.checker(@(@args), +).check(value);
        },
        @is_known
    "#
    ))
}

/// Generates the member `isKnown` for a variant with a fallback case and other
/// cases.
fn is_known(ctx: &SchemaCtx, def: &ir::Def) -> Result<Code> {
    let ir::DefKind::VariantType(variant) = &def.kind else {
        return Ok(Code::new());
    };
    let types = VariantTypes::new(ctx, def, variant)?;
    if types.fallback.is_none() || types.cases.is_empty() {
        return Ok(Code::new());
    }
    let known_type = TypeExpr::union(types.cases);
    let known_check = variant_check(ctx, def, variant, Fallback::Exclude)?;
    let name = ts_ident(def.name.as_str());
    let signature = if def.vars.is_empty() {
        quote!("isKnown(value: @name)")
    } else {
        let vars = type_params(def);
        let params = checker_params(def);
        quote!("isKnown@vars(value: @name@vars, @(@params), +)")
    };
    Ok(quote!(
        r#"
        /** Indicates whether the value holds a case other than the fallback case. */
        @signature: value is @known_type {
            return __sidex_types.checker<unknown>((): __sidex_types.Check => @known_check).is(value);
        },
    "#
    ))
}

/// Generates the parameters for the checkers of the type arguments of `def`.
fn checker_params(def: &ir::Def) -> Vec<Code> {
    def.vars
        .iter()
        .map(|var| {
            let param = checker_param(var);
            let var = ts_ident(var.name.as_str());
            quote!("@param: __sidex_types.Checker<@var>")
        })
        .collect()
}

/// Name of the parameter for the checker of the type argument for `var`.
fn checker_param(var: &ir::TypeVar) -> String {
    format!("__check_{}", var.name.as_str())
}

/// Generates the check for values of the definition `def`.
fn def_check(ctx: &SchemaCtx, def: &ir::Def) -> Result<Code> {
    match &def.kind {
        ir::DefKind::TypeAlias(alias) => Ok(type_check(ctx, def, &alias.aliased)),
        ir::DefKind::WrapperType(wrapper) => Ok(wrapper_check(ctx, def, &wrapper.wrapped)),
        ir::DefKind::OpaqueType(_) => opaque_check(def),
        ir::DefKind::RecordType(record) => record_check(ctx, def, record),
        ir::DefKind::VariantType(variant) => variant_check(ctx, def, variant, Fallback::Include),
    }
}

fn wrapper_check(ctx: &SchemaCtx, def: &ir::Def, wrapped: &ir::Type) -> Code {
    let check = type_check(ctx, def, wrapped);
    let unit = ctx.bundle_ctx.unit;
    let is_type_var = matches!(unit.resolve_aliases(wrapped).kind, ir::TypeKind::TypeVar(_));
    if is_type_var || unit.wrapped_record(wrapped).is_some() {
        // Checks for payloads treat records differently.
        quote!("__sidex_types.wrapper(@check)")
    } else {
        check
    }
}

fn opaque_check(def: &ir::Def) -> Result<Code> {
    let types = match opaque_type_attrs(def)?.typ {
        Some(union) => union.types.into_iter().map(json_type_name).collect(),
        None => vec![json_type_name(JsonType::Any)],
    };
    Ok(quote!("__sidex_types.jsonShape([@(@types), +])"))
}

fn json_type_name(typ: JsonType) -> &'static str {
    match typ {
        JsonType::Null => r#""null""#,
        JsonType::Boolean => r#""boolean""#,
        JsonType::Number => r#""number""#,
        JsonType::String => r#""string""#,
        JsonType::Array => r#""array""#,
        JsonType::Object => r#""object""#,
        JsonType::Any => r#""any""#,
    }
}

fn record_check(ctx: &SchemaCtx, def: &ir::Def, record: &ir::RecordTypeDef) -> Result<Code> {
    let attrs = record_type_attrs(def)?;
    let mut fields = Vec::new();
    let mut inline = Vec::new();
    for field in &record.fields {
        let field_attrs = field_attrs(field)?;
        let check = type_check(ctx, def, &field.typ);
        if field_attrs.inline {
            inline.push(check);
        } else {
            let name = string_literal(&attrs.field_name(field, &field_attrs));
            let optional = field.is_optional.to_string();
            fields.push(quote!("[@name, @check, @optional]"));
        }
    }
    Ok(quote!(
        "__sidex_types.record([@(@fields), +], [@(@inline), +])"
    ))
}

/// Whether a check accepts the values of a variant's fallback case.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fallback {
    Include,
    Exclude,
}

fn variant_check(
    ctx: &SchemaCtx,
    def: &ir::Def,
    variant: &ir::VariantTypeDef,
    fallback: Fallback,
) -> Result<Code> {
    let attrs = variant_type_attrs(def)?;
    let tag = string_literal(&attrs.tag);
    let mode = match attrs.tagged {
        JsonTaggedAttr::Externally => r#""external""#,
        JsonTaggedAttr::Internally => r#""internal""#,
        JsonTaggedAttr::Adjacently => r#""adjacent""#,
        JsonTaggedAttr::Implicitly => r#""implicit""#,
    };
    let mut cases = Vec::new();
    let mut fallback_arg = Code::new();
    for case in &variant.variants {
        let case_attrs = variant_attrs(case)?;
        if case_attrs.fallback {
            if fallback == Fallback::Include {
                let check = type_check(ctx, def, fallback_payload(case));
                fallback_arg = quote!(", @check");
            }
            continue;
        }
        let name = string_literal(&attrs.variant_name(case, &case_attrs));
        let (payload, content) = match &case.typ {
            None => (Code::from("null"), "null".to_owned()),
            Some(typ) => {
                let content = match Payload::new(ctx.bundle_ctx.unit, &attrs, &case_attrs, typ) {
                    Payload::Merged => "null".to_owned(),
                    Payload::Field(content) => string_literal(&content),
                    Payload::Inferred(content) => format!("[{}]", string_literal(&content)),
                };
                (type_check(ctx, def, typ), content)
            }
        };
        cases.push(quote!("[@name, @payload, @content]"));
    }
    Ok(quote!(
        "__sidex_types.variant(@mode, @tag, [@(@cases), +]@fallback_arg)"
    ))
}

/// Generates the check for values of the type `typ`, which occurs in `def`.
fn type_check(ctx: &SchemaCtx, def: &ir::Def, typ: &ir::Type) -> Code {
    let instance = match &typ.kind {
        ir::TypeKind::TypeVar(var) => return lazy_check(&checker_param(&def[var.idx])),
        ir::TypeKind::Instance(instance) => instance,
    };
    let args = instance
        .subst
        .iter()
        .map(|arg| type_check(ctx, def, arg))
        .collect::<Vec<_>>();
    let target = &ctx.bundle_ctx.unit[instance.def];
    match (ctx.bundle_ctx.unit.builtin(target), args.as_slice()) {
        (Some(ir::Builtin::Sequence), [element]) => quote!("__sidex_types.sequence(@element)"),
        (Some(ir::Builtin::Map), [key, value]) => quote!("__sidex_types.map(@key, @value)"),
        (Some(_), _) => {
            let name = string_literal(target.name.as_str());
            quote!("__sidex_types.builtin(@name)")
        }
        (None, []) => lazy_check(&ctx.def_name(instance.def)),
        (None, args) => {
            let name = ctx.def_name(instance.def);
            let checkers = args
                .iter()
                .zip(&instance.subst)
                .map(|(check, arg)| {
                    let typ = ctx.resolve_type(def, arg);
                    quote!("__sidex_types.checker<@typ>((): __sidex_types.Check => @check)")
                })
                .collect::<Vec<_>>();
            lazy_check(&quote!("@name.checker(@(@checkers), +)").to_string())
        }
    }
}

/// Generates a check that evaluates `checker` on first use, because it may refer
/// to a constant that is defined later.
fn lazy_check(checker: &str) -> Code {
    quote!("__sidex_types.lazy((): __sidex_types.Checker<unknown> => @checker)")
}
