//! JSON representation of variant cases.

use sidex_attrs_json::JsonTaggedAttr;
use sidex_attrs_json::JsonVariantAttrs;
use sidex_attrs_json::JsonVariantTypeAttrs;
use sidex_attrs_json::variant_attrs;
use sidex_attrs_json::variant_type_attrs;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::context::SchemaCtx;
use crate::type_expr::TypeExpr;
use crate::type_expr::string_literal;

/// How an internally or adjacently tagged object contains the payload of a case.
pub enum Payload {
    /// The fields of the payload are next to the tag.
    Merged,
    /// The payload is the value of the field with the given name.
    Field(String),
    /// The payload is the value of the field with the given name unless it is a
    /// type variable instantiated with a record. In this case, it is merged.
    Inferred(String),
}

impl Payload {
    /// Determines the location of the payload `typ` of a case.
    pub fn new(
        unit: &ir::Ir,
        attrs: &JsonVariantTypeAttrs,
        case_attrs: &JsonVariantAttrs,
        typ: &ir::Type,
    ) -> Self {
        let content = attrs.content_name(case_attrs).to_owned();
        if attrs.tagged != JsonTaggedAttr::Internally || case_attrs.content.is_some() {
            Self::Field(content)
        } else if unit.wrapped_record(typ).is_some() {
            Self::Merged
        } else {
            Self::Inferred(content)
        }
    }
}

/// Types of the JSON representation of a variant.
pub struct VariantTypes {
    /// Types of the cases other than the fallback case.
    pub cases: Vec<TypeExpr>,
    /// Type of the payload of the fallback case.
    pub fallback: Option<TypeExpr>,
}

impl VariantTypes {
    /// Generates the types for the variant `def`.
    pub fn new(ctx: &SchemaCtx, def: &ir::Def, variant: &ir::VariantTypeDef) -> Result<Self> {
        let attrs = variant_type_attrs(def)?;
        let mut types = Self {
            cases: Vec::new(),
            fallback: None,
        };
        for case in &variant.variants {
            let case_attrs = variant_attrs(case)?;
            if case_attrs.fallback {
                types.fallback = Some(ctx.resolve_type(def, fallback_payload(case)));
            } else {
                types
                    .cases
                    .push(case_type(ctx, def, case, &attrs, &case_attrs));
            }
        }
        Ok(types)
    }
}

/// The payload of the fallback case `case`.
pub fn fallback_payload(case: &ir::Variant) -> &ir::Type {
    case.typ
        .as_ref()
        .expect("the compiler rejects fallback cases without payload")
}

/// Generates the type of a case other than the fallback case.
fn case_type(
    ctx: &SchemaCtx,
    def: &ir::Def,
    case: &ir::Variant,
    attrs: &JsonVariantTypeAttrs,
    case_attrs: &JsonVariantAttrs,
) -> TypeExpr {
    let unit = ctx.bundle_ctx.unit;
    let name = string_literal(&attrs.variant_name(case, case_attrs));
    let tag = string_literal(&attrs.tag);
    let Some(typ) = &case.typ else {
        return match attrs.tagged {
            JsonTaggedAttr::Externally | JsonTaggedAttr::Implicitly => TypeExpr::name(&name),
            JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => {
                TypeExpr(quote!("{ @tag: @name }"))
            }
        };
    };
    let payload = ctx.resolve_type(def, typ);
    match attrs.tagged {
        JsonTaggedAttr::Externally => return TypeExpr(quote!("{ @name: @payload }")),
        JsonTaggedAttr::Implicitly => return payload,
        JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => {}
    }
    let merged = TypeExpr(quote!("({ @tag: @name } & @payload)"));
    let nested = |content: &str| {
        let content = string_literal(content);
        TypeExpr(quote!("{ @tag: @name, @content: @payload }"))
    };
    match Payload::new(unit, attrs, case_attrs, typ) {
        Payload::Merged => merged,
        Payload::Field(content) => nested(&content),
        Payload::Inferred(content) if contains_var(&unit.resolve_aliases(typ)) => {
            TypeExpr::union([nested(&content), merged])
        }
        Payload::Inferred(content) => nested(&content),
    }
}

/// Whether `typ` contains a type variable.
fn contains_var(typ: &ir::Type) -> bool {
    match &typ.kind {
        ir::TypeKind::TypeVar(_) => true,
        ir::TypeKind::Instance(instance) => instance.subst.iter().any(contains_var),
    }
}
