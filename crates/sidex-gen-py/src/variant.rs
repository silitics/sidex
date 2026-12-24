//! Generation of unions for variants.
//!
//! A variant becomes a type alias for the union of its cases. Depending on the
//! tagging, a case is a string literal, the type of its payload, or a model
//! generated for it. All models have a method `payload` returning the payload in
//! its original type.

use std::collections::BTreeSet;

use sidex_attrs_json::JsonTaggedAttr;
use sidex_attrs_json::JsonVariantAttrs;
use sidex_attrs_json::JsonVariantTypeAttrs;
use sidex_attrs_json::json_keys;
use sidex_attrs_json::record_type_attrs;
use sidex_attrs_json::variant_attrs;
use sidex_attrs_json::variant_type_attrs;
use sidex_codegen::Code;
use sidex_codegen::quote;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;

use crate::context::SchemaCtx;
use crate::context::schema_alias;
use crate::record::allocate_names;
use crate::record::attr_names as record_attr_names;
use crate::record::payload_field;
use crate::record::plain_field;
use crate::record::record_field;
use crate::syntax::def_name;
use crate::syntax::doc_comment;
use crate::syntax::generic_base;
use crate::syntax::py_ident;
use crate::syntax::string_literal;
use crate::syntax::subscript;
use crate::syntax::type_vars;

/// Generates the type alias for the variant `def` and the models of its cases.
pub(crate) fn generate(
    ctx: &SchemaCtx,
    def: &ir::Def,
    variant: &ir::VariantTypeDef,
) -> Result<Code> {
    let attrs = variant_type_attrs(def)?;
    let cases = variant
        .variants
        .iter()
        .map(|case| Case::new(def, &attrs, case))
        .collect::<Result<Vec<_>>>()?;
    let models = Models {
        ctx,
        def,
        attrs: &attrs,
        tag_attr: tag_attr(ctx, &attrs, &cases)?,
        cases: &cases,
    };
    let discriminator = match attrs.tagged {
        JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => Some(&*models.tag_attr),
        JsonTaggedAttr::Externally | JsonTaggedAttr::Implicitly => None,
    };

    let mut union = Union::default();
    let mut classes = Vec::new();
    let mut fallback = None;
    for case in &cases {
        if case.attrs.fallback {
            classes.push(models.fallback(case));
            fallback = Some(case.class_expr());
            continue;
        }
        match (attrs.tagged, &case.def.typ) {
            (JsonTaggedAttr::Implicitly | JsonTaggedAttr::Externally, None) => {
                union.push_literal(string_literal(&case.json_name));
            }
            (JsonTaggedAttr::Implicitly, Some(typ)) => {
                union.members.push(Member::Type(ctx.resolve_type(def, typ)));
            }
            (JsonTaggedAttr::Externally, Some(typ)) => {
                classes.push(models.external(case, typ));
                union.members.push(Member::Type(case.class_expr()));
            }
            (JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently, _) => {
                classes.push(models.tagged(case)?);
                union.members.push(Member::Type(case.class_expr()));
            }
        }
    }

    let known = union.render(attrs.tagged, discriminator);
    let typ = match fallback {
        Some(fallback) if known.is_empty() => fallback,
        // The fallback case only holds values that no other case holds.
        Some(fallback) => first_match(&format!("{known} | {fallback}")),
        None if known.is_empty() => "_sidex.Never".to_owned(),
        None => known,
    };
    let name = def_name(def);
    let params = subscript(&type_vars(def));
    let docs = doc_comment(ctx.unit, def)?;
    let alias = quote!(
        r#"


        @(@docs)*
        type @name@params = @typ
        "#
    );
    classes.push(alias);
    Ok(quote!("@(@classes)*"))
}

/// The names of the classes generated for the cases of a variant.
pub(crate) fn class_names(def: &ir::Def, variant: &ir::VariantTypeDef) -> Result<Vec<String>> {
    let tagged = variant_type_attrs(def)?.tagged;
    let mut names = Vec::new();
    for case in &variant.variants {
        let has_class = match tagged {
            JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => true,
            JsonTaggedAttr::Externally => case.typ.is_some(),
            JsonTaggedAttr::Implicitly => variant_attrs(case)?.fallback,
        };
        if has_class {
            names.push(class_name(def, case));
        }
    }
    Ok(names)
}

fn class_name(def: &ir::Def, case: &ir::Variant) -> String {
    format!("{}_{}", def.name.as_str(), case.name.as_str())
}

/// Case of a variant.
struct Case<'g> {
    def: &'g ir::Variant,
    attrs: JsonVariantAttrs,
    /// Name in the JSON representation.
    json_name: String,
    /// Name of the class generated for the case.
    class_name: String,
    /// Type variables of the variant that occur in the payload, in the order of
    /// their declaration.
    vars: Vec<&'g str>,
}

impl<'g> Case<'g> {
    fn new(
        def: &'g ir::Def,
        type_attrs: &JsonVariantTypeAttrs,
        case: &'g ir::Variant,
    ) -> Result<Self> {
        let attrs = variant_attrs(case)?;
        Ok(Self {
            def: case,
            json_name: type_attrs.variant_name(case, &attrs),
            attrs,
            class_name: class_name(def, case),
            vars: def
                .vars
                .iter()
                .enumerate()
                .filter(|(idx, _)| case.typ.as_ref().is_some_and(|typ| uses_var(typ, *idx)))
                .map(|(_, var)| var.name.as_str())
                .collect(),
        })
    }

    /// The class of the case with its type variables as arguments.
    fn class_expr(&self) -> String {
        format!("{}{}", self.class_name, subscript(&self.vars))
    }
}

/// Whether the type variable at `idx` occurs in `typ`.
fn uses_var(typ: &ir::Type, idx: usize) -> bool {
    match &typ.kind {
        ir::TypeKind::TypeVar(var) => var.idx.idx() == idx,
        ir::TypeKind::Instance(instance) => instance.subst.iter().any(|arg| uses_var(arg, idx)),
    }
}

/// Union of all cases except the fallback case.
#[derive(Default)]
struct Union {
    members: Vec<Member>,
}

/// Member of a [`Union`].
enum Member {
    /// String literals of consecutive cases without payloads.
    Literals(Vec<String>),
    /// Type of a payload or class of a case.
    Type(String),
}

impl Union {
    /// Adds a string literal to the union.
    fn push_literal(&mut self, literal: String) {
        if let Some(Member::Literals(literals)) = self.members.last_mut() {
            literals.push(literal);
        } else {
            self.members.push(Member::Literals(vec![literal]));
        }
    }

    /// Renders the union, which is empty if there are no members.
    ///
    /// The attribute `discriminator` names the case if every case has a model.
    fn render(&self, tagged: JsonTaggedAttr, discriminator: Option<&str>) -> String {
        let members = self
            .members
            .iter()
            .map(|member| {
                match member {
                    Member::Literals(literals) => format!("_typing.Literal{}", subscript(literals)),
                    Member::Type(typ) => typ.clone(),
                }
            })
            .collect::<Vec<_>>();
        let union = members.join(" | ");
        if members.len() <= 1 {
            return union;
        }
        match discriminator {
            Some(name) => {
                let name = string_literal(name);
                format!("_typing.Annotated[{union}, pydantic.Discriminator({name})]")
            }
            None if tagged == JsonTaggedAttr::Implicitly => first_match(&union),
            None => union,
        }
    }
}

/// The type `union` where the first matching member determines the value.
fn first_match(union: &str) -> String {
    format!("_typing.Annotated[{union}, pydantic.Field(union_mode=\"left_to_right\")]")
}

/// The name of the attribute with the name of the case, which all models share.
///
/// Models also accept attribute names as keys of JSON objects. So the attribute must not
/// have the name of a key that belongs to a payload. The model of the fallback case has
/// no such attribute.
fn tag_attr(ctx: &SchemaCtx, attrs: &JsonVariantTypeAttrs, cases: &[Case]) -> Result<String> {
    let mut payload_keys = BTreeSet::new();
    for case in cases.iter().filter(|case| !case.attrs.fallback) {
        if let Some((def, record)) = merged_record(ctx, attrs, case) {
            payload_keys.extend(json_keys(ctx.unit, def, record)?.into_iter().flatten());
        } else if case.def.typ.is_some() {
            payload_keys.insert(attrs.content_name(&case.attrs).to_owned());
        }
    }
    let payload_keys = payload_keys.iter().map(String::as_str).collect();
    let mut names = ctx.attr_names(&["payload"]);
    Ok(names.allocate_avoiding(&attrs.tag, &payload_keys))
}

/// The record with the payload of `case` if its fields are next to the tag.
fn merged_record<'g>(
    ctx: &SchemaCtx<'g>,
    attrs: &JsonVariantTypeAttrs,
    case: &Case,
) -> Option<(&'g ir::Def, &'g ir::RecordTypeDef)> {
    let typ = case.def.typ.as_ref()?;
    if !attrs.is_payload_merged(ctx.unit, &case.attrs, typ) {
        return None;
    }
    let ir::TypeKind::Instance(instance) = ctx.unit.resolve_aliases(typ).kind else {
        return None;
    };
    let def = &ctx.unit[instance.def];
    match &def.kind {
        ir::DefKind::RecordType(record) => Some((def, record)),
        _ => None,
    }
}

/// Generates the models of the cases of a variant.
struct Models<'g> {
    ctx: &'g SchemaCtx<'g>,
    def: &'g ir::Def,
    attrs: &'g JsonVariantTypeAttrs,
    /// Name of the attribute with the name of the case.
    tag_attr: String,
    cases: &'g [Case<'g>],
}

impl Models<'_> {
    /// Generates the model of an externally tagged case with the given payload.
    fn external(&self, case: &Case, typ: &ir::Type) -> Code {
        let typ = self.ctx.resolve_type(self.def, typ);
        let field = plain_field("value", &case.json_name, &typ, None);
        let payload = field_payload("value", &typ);
        model("_sidex.ExternalCase", case, vec![field], Some(payload))
    }

    /// Generates the model of an internally or adjacently tagged case.
    fn tagged(&self, case: &Case) -> Result<Code> {
        let tag_value = string_literal(&case.json_name);
        let mut names = self.ctx.attr_names(&["payload", &self.tag_attr]);
        let mut fields = vec![plain_field(
            &self.tag_attr,
            &self.attrs.tag,
            &format!("_typing.Literal[{tag_value}]"),
            Some(&tag_value),
        )];
        let Some(typ) = &case.def.typ else {
            return Ok(model("_sidex.Model", case, fields, None));
        };
        let resolved = self.ctx.unit.resolve_aliases(typ);
        let payload = if let Some((record_def, record)) = merged_record(self.ctx, self.attrs, case)
            && let ir::TypeKind::Instance(instance) = &resolved.kind
        {
            let names = allocate_names(self.ctx, record_def, record, &mut names)?;
            fields.extend(self.merged_fields(instance, record, &names)?);
            let typ = self.ctx.resolve_type(self.def, &resolved);
            self.merged_payload(instance.def, record, &names, &typ)?
        } else {
            let json_name = self.attrs.content_name(&case.attrs);
            let name = names.allocate(json_name);
            let typ = self.ctx.resolve_type(self.def, typ);
            let is_type_var = matches!(resolved.kind, ir::TypeKind::TypeVar(_));
            fields.push(
                if is_type_var && self.attrs.may_merge_payload(&case.attrs) {
                    payload_field(&name, json_name, &typ)
                } else {
                    plain_field(&name, json_name, &typ, None)
                },
            );
            field_payload(&name, &typ)
        };
        Ok(model("_sidex.Model", case, fields, Some(payload)))
    }

    /// Generates the model of the fallback case, whose payload is the entire
    /// value.
    ///
    /// For explicitly tagged variants, the model rejects values that name another
    /// case, so that their invalid payloads do not fall back.
    fn fallback(&self, case: &Case) -> Code {
        let typ = case
            .def
            .typ
            .as_ref()
            .expect("the compiler rejects fallback cases without payload");
        let typ = self.ctx.resolve_type(self.def, typ);
        let class_name = &case.class_name;
        let generic_base = generic_base(&case.vars);
        let payload = field_payload("root", &typ);

        let known_names = self
            .cases
            .iter()
            .filter(|case| !case.attrs.fallback)
            .map(|case| string_literal(&case.json_name))
            .collect::<Vec<_>>()
            .join(", ");
        let reject_known = match self.attrs.tagged {
            _ if known_names.is_empty() => None,
            JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => {
                let tag = string_literal(&self.attrs.tag);
                Some(quote!(
                    "_sidex.reject_known_tagged(value, @tag, frozenset({@known_names}))"
                ))
            }
            JsonTaggedAttr::Externally => {
                Some(quote!(
                    "_sidex.reject_known_external(value, frozenset({@known_names}))"
                ))
            }
            // Implicitly tagged variants try the fallback case last.
            JsonTaggedAttr::Implicitly => None,
        };
        let validator = reject_known.map(|reject_known| {
            quote!(
                r#"
                @@pydantic.model_validator(mode="before")
                @@classmethod
                def _sidex_fallback(cls, value: object) -> object:
                    return @reject_known
                "#
            )
        });
        let body = class_body(validator.into_iter().collect(), Some(payload));
        quote!(
            r#"


            class @class_name(pydantic.RootModel[_typing.Any]@generic_base):
                root: @typ

                @(@body)*
            "#
        )
    }

    /// Generates the fields of a record payload, which are next to the tag, as
    /// attributes with the given names.
    ///
    /// Deriving the model from the class of the record is not an option. The
    /// record may belong to another schema, whose module is only imported for
    /// type checking.
    fn merged_fields(
        &self,
        instance: &ir::InstanceType,
        record: &ir::RecordTypeDef,
        names: &[String],
    ) -> Result<Vec<Code>> {
        let attrs = record_type_attrs(&self.ctx.unit[instance.def])?;
        record
            .fields
            .iter()
            .zip(names)
            .map(|(field, name)| {
                let typ = field.typ.substitute(&instance.subst);
                let typ = self.ctx.resolve_type(self.def, &typ);
                record_field(field, &attrs, name, &typ)
            })
            .collect()
    }

    /// Generates the method `payload` constructing the record `def_ref` of type
    /// `typ` from the attributes with the given names.
    fn merged_payload(
        &self,
        def_ref: ir::DefRef,
        record: &ir::RecordTypeDef,
        names: &[String],
        typ: &str,
    ) -> Result<Code> {
        let args = record_attr_names(self.ctx, &self.ctx.unit[def_ref], record)?
            .iter()
            .zip(names)
            .map(|(param, name)| format!("{param}=self.{name}"))
            .collect::<Vec<_>>()
            .join(", ");
        let is_sibling =
            def_ref.bundle == self.ctx.bundle_idx && def_ref.schema != self.ctx.schema_idx;
        // The module only imports its siblings for type checking.
        let import = is_sibling.then(|| {
            let schema = &self.ctx.unit[def_ref.schema].name;
            let module = py_ident(schema);
            let alias = schema_alias(schema);
            quote!("from . import @module as @alias")
        });
        Ok(quote!(
            r#"
            def payload(self) -> "@typ":
                @(@import)*
                return @typ(@args)
            "#
        ))
    }
}

/// Generates a model with the given base class, fields, and method `payload`.
fn model(base: &str, case: &Case, fields: Vec<Code>, payload: Option<Code>) -> Code {
    let class_name = &case.class_name;
    let generic_base = generic_base(&case.vars);
    let body = class_body(fields, payload);
    quote!(
        r#"


        class @class_name(@base@generic_base):
            model_config = pydantic.ConfigDict(populate_by_name=True, serialize_by_alias=True, defer_build=True)

            @(@body)*
        "#
    )
}

/// Separates the method `payload` from the members before it with a blank line.
fn class_body(mut members: Vec<Code>, payload: Option<Code>) -> Vec<Code> {
    if let Some(payload) = payload {
        if !members.is_empty() {
            members.push(Code::new());
        }
        members.push(payload);
    }
    members
}

/// Generates the method `payload` returning the value of an attribute.
fn field_payload(name: &str, typ: &str) -> Code {
    quote!(
        r#"
        def payload(self) -> "@typ":
            return self.@name
        "#
    )
}
