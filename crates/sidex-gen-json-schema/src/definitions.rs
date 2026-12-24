//! Translation of definitions to schemas.
//!
//! [`generate_definitions`] translates all definitions and the instances of
//! generic definitions that they mention. Schemas usually refer to other
//! definitions with `$ref`. Where the JSON representation merges a value into
//! the surrounding object, they contain the properties instead.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::btree_map::Entry;
use std::mem;

use sidex::Shaped;
use sidex::types::JsonValue;
use sidex_attrs_api::render_doc_prelude;
use sidex_attrs_api::render_group_prelude;
use sidex_attrs_api::stability_of;
use sidex_attrs_json::JsonTaggedAttr;
use sidex_attrs_json::JsonVariantAttrs;
use sidex_attrs_json::JsonVariantTypeAttrs;
use sidex_attrs_json::field_attrs;
use sidex_attrs_json::opaque_type_attrs;
use sidex_attrs_json::record_type_attrs;
use sidex_attrs_json::types::JsonType;
use sidex_attrs_json::types::JsonUnionType;
use sidex_attrs_json::variant_attrs;
use sidex_attrs_json::variant_type_attrs;
use sidex_gen::diagnostics::Diagnostic;
use sidex_gen::diagnostics::Result;
use sidex_gen::ir;
use sidex_types_json_schema::Any;
use sidex_types_json_schema::ArrayKeywords;
use sidex_types_json_schema::MaybeArray;
use sidex_types_json_schema::Metadata;
use sidex_types_json_schema::ObjectKeywords;
use sidex_types_json_schema::Schema;
use sidex_types_json_schema::SchemaObject;
use sidex_types_json_schema::SchemaRef;
use sidex_types_json_schema::SubschemaKeywords;
use sidex_types_json_schema::Type;

use crate::schemas;

/// Schema of a definition.
pub(crate) struct Definition {
    /// The schema.
    pub(crate) schema: SchemaObject,
    /// Names of the definitions that the schema refers to.
    pub(crate) references: BTreeSet<String>,
}

/// Generates the schemas of all definitions of the user's bundles by name.
///
/// Schemas refer to each other by name with the prefix `ref_prefix`.
pub(crate) fn generate_definitions(
    unit: &ir::Ir,
    ref_prefix: &str,
) -> Result<BTreeMap<String, Definition>> {
    let mut translator = Translator {
        unit,
        ref_prefix,
        references: BTreeSet::new(),
        pending: Vec::new(),
        inlined: Vec::new(),
    };
    for (schema_idx, schema) in unit.schemas.iter().enumerate() {
        if unit[schema.bundle].is_internal {
            continue;
        }
        let schema_idx = ir::SchemaIdx::from(schema_idx);
        for (def_idx, def) in unit.defs_of(schema_idx) {
            let vars = (0..def.vars.len())
                .map(|idx| {
                    let var = ir::TypeVarType::new(ir::TypeVarIdx::from(idx));
                    ir::Type::new(ir::TypeKind::TypeVar(var))
                })
                .collect();
            let def_ref = ir::DefRef::new(schema.bundle, schema_idx, def_idx);
            translator
                .pending
                .push(ir::InstanceType::new(def_ref).with_subst(vars));
        }
    }

    let mut defs = BTreeMap::new();
    while let Some(instance) = translator.pending.pop() {
        if let Entry::Vacant(entry) = defs.entry(translator.instance_name(&instance)) {
            let schema = translator.definition(&instance)?;
            let references = mem::take(&mut translator.references);
            entry.insert(Definition { schema, references });
        }
    }
    Ok(defs)
}

/// Translates definitions and types to schemas.
struct Translator<'g> {
    unit: &'g ir::Ir,
    ref_prefix: &'g str,
    /// References of the current definition.
    references: BTreeSet<String>,
    /// Instances to generate definitions for.
    pending: Vec<ir::InstanceType>,
    /// Definitions whose schemas are being generated in place.
    inlined: Vec<ir::DefIdx>,
}

impl Translator<'_> {
    /// Generates the schema of a definition.
    fn definition(&mut self, instance: &ir::InstanceType) -> Result<SchemaObject> {
        let def = &self.unit[instance.def];
        let mut schema = self.inline_schema(instance)?;
        if let ir::DefKind::RecordType(_) = &def.kind {
            schema.object_keywords.unevaluated_properties = Some(Box::new(Schema::Bool(false)));
        }
        let stability = stability_of(&def.typed_attrs)?;
        let description = format!(
            "{}{}{}",
            render_doc_prelude(&stability),
            render_group_prelude(self.unit, def),
            def.docs.as_deref().unwrap_or_default().trim()
        );
        let description = description.trim_end();
        schema.set_metadata(Box::new(
            Metadata::new()
                .with_description((!description.is_empty()).then(|| description.to_owned()))
                .with_deprecated(stability.deprecated.is_some().then_some(true)),
        ));
        Ok(schema)
    }

    /// Generates the schema for the use of a type.
    ///
    /// It is a reference unless the type is built in. Type variables admit all
    /// values.
    fn type_schema(&mut self, typ: &ir::Type) -> Result<SchemaObject> {
        let ir::TypeKind::Instance(instance) = &typ.kind else {
            return Ok(SchemaObject::new());
        };
        if let Some(builtin) = self.unit.builtin(&self.unit[instance.def]) {
            return self.builtin_schema(builtin, &instance.subst);
        }
        let name = self.instance_name(instance);
        let reference = SchemaRef::new(format!("{}{name}", self.ref_prefix));
        self.references.insert(name);
        self.pending.push(instance.clone());
        Ok(SchemaObject::new().with_reference(Some(reference)))
    }

    /// Generates the schema of a definition for use in place, which does not
    /// restrict additional properties.
    fn inline_schema(&mut self, instance: &ir::InstanceType) -> Result<SchemaObject> {
        let def = &self.unit[instance.def];
        match &def.kind {
            ir::DefKind::TypeAlias(alias) => {
                let aliased = alias.aliased.substitute(&instance.subst);
                self.type_schema(&self.unit.resolve_aliases(&aliased))
            }
            ir::DefKind::WrapperType(wrapper) => {
                self.type_schema(&wrapper.wrapped.substitute(&instance.subst))
            }
            ir::DefKind::OpaqueType(_) => {
                let attrs = opaque_type_attrs(def)?;
                let schema = attrs
                    .typ
                    .as_ref()
                    .map_or_else(SchemaObject::new, json_type_schema);
                Ok(schema.with_reference(attrs.schema.map(SchemaRef::new)))
            }
            ir::DefKind::RecordType(record) => {
                if self.inlined.contains(&instance.def.def) {
                    return Err(Box::new(Diagnostic::error(format!(
                        "Record `{}` contains itself inline.",
                        self.unit.def_path(def)
                    ))));
                }
                self.inlined.push(instance.def.def);
                let schema = self.record_schema(def, record, &instance.subst)?;
                self.inlined.pop();
                Ok(schema)
            }
            ir::DefKind::VariantType(variant) => {
                if self.inlined.contains(&instance.def.def) {
                    return self
                        .type_schema(&ir::Type::new(ir::TypeKind::Instance(instance.clone())));
                }
                self.inlined.push(instance.def.def);
                let schema = self.variant_schema(def, variant, &instance.subst)?;
                self.inlined.pop();
                Ok(schema)
            }
        }
    }

    /// Generates the schema of a value whose properties are merged into the
    /// surrounding object.
    fn merged_schema(&mut self, typ: &ir::Type) -> Result<SchemaObject> {
        match self.unit.wrapped_record(typ) {
            Some(record) => self.inline_schema(&record),
            None => self.value_schema(typ),
        }
    }

    /// Generates the schema of a value in place of a reference to its definition.
    fn value_schema(&mut self, typ: &ir::Type) -> Result<SchemaObject> {
        match &typ.kind {
            ir::TypeKind::Instance(instance)
                if self.unit.builtin(&self.unit[instance.def]).is_none() =>
            {
                self.inline_schema(instance)
            }
            _ => self.type_schema(typ),
        }
    }

    /// Generates the schema of a record with the type arguments `args`.
    fn record_schema(
        &mut self,
        def: &ir::Def,
        record: &ir::RecordTypeDef,
        args: &[ir::Type],
    ) -> Result<SchemaObject> {
        let attrs = record_type_attrs(def)?;
        let mut properties = sidex::types::Map::default();
        let mut required = Vec::new();
        let mut inline = Vec::new();
        for field in &record.fields {
            let field_attrs = field_attrs(field)?;
            let typ = field.typ.substitute(args);
            if field_attrs.inline {
                inline.push(self.merged_schema(&typ)?.into());
                continue;
            }
            let name = attrs.field_name(field, &field_attrs);
            if !field.is_optional {
                required.push(name.clone());
            }
            properties.insert(name, self.type_schema(&typ)?.into());
        }
        let mut schema = schemas::object(
            ObjectKeywords::new()
                .with_properties(Some(properties))
                .with_required(Some(required)),
        );
        if !inline.is_empty() {
            schema.set_subschema_keywords(Box::new(
                SubschemaKeywords::new().with_all_of(Some(inline)),
            ));
        }
        Ok(schema)
    }

    /// Generates the schema of a variant with the type arguments `args`.
    fn variant_schema(
        &mut self,
        def: &ir::Def,
        variant: &ir::VariantTypeDef,
        args: &[ir::Type],
    ) -> Result<SchemaObject> {
        let attrs = variant_type_attrs(def)?;
        let mut names = Vec::new();
        let mut cases = Vec::new();
        let mut has_payloads = false;
        let mut fallback = None;
        for case in &variant.variants {
            let case_attrs = variant_attrs(case)?;
            if case_attrs.fallback {
                let typ = case
                    .typ
                    .as_ref()
                    .expect("the compiler rejects fallback cases without payload");
                fallback = Some(self.type_schema(&typ.substitute(args))?);
                continue;
            }
            let name = attrs.variant_name(case, &case_attrs);
            cases.push(Schema::from(match &case.typ {
                Some(typ) => {
                    has_payloads = true;
                    self.payload_case_schema(&attrs, &case_attrs, &name, &typ.substitute(args))?
                }
                None => {
                    match attrs.tagged {
                        JsonTaggedAttr::Externally | JsonTaggedAttr::Implicitly => {
                            schemas::constant(&name)
                        }
                        JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => {
                            schemas::tagged(&attrs.tag, &name, None)
                        }
                    }
                }
            }));
            names.push(name);
        }
        if cases.is_empty() {
            return Ok(fallback.unwrap_or_else(schemas::never));
        }
        let known = if !has_payloads {
            let values = names.into_iter().map(|name| {
                match attrs.tagged {
                    JsonTaggedAttr::Externally | JsonTaggedAttr::Implicitly => Any::from(name),
                    JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => {
                        Any::from_iter([(attrs.tag.clone(), name)])
                    }
                }
            });
            SchemaObject::new().with_allowed_values(Some(values.collect()))
        } else if attrs.tagged == JsonTaggedAttr::Implicitly {
            // Without an explicit tag, a value may match several cases.
            schemas::any_of(cases)
        } else {
            SchemaObject::new().with_subschema_keywords(Box::new(
                SubschemaKeywords::new().with_one_of(Some(cases)),
            ))
        };
        Ok(match fallback {
            // Values of the other cases may also match the fallback's payload.
            Some(fallback) => schemas::any_of(vec![known.into(), fallback.into()]),
            None => known,
        })
    }

    /// Generates the schema of a case with a payload.
    fn payload_case_schema(
        &mut self,
        attrs: &JsonVariantTypeAttrs,
        case_attrs: &JsonVariantAttrs,
        name: &str,
        typ: &ir::Type,
    ) -> Result<SchemaObject> {
        if attrs.is_payload_merged(self.unit, case_attrs, typ) {
            let payload = self.merged_schema(typ)?;
            return Ok(schemas::merge_tag(&attrs.tag, name, payload));
        }
        match attrs.tagged {
            JsonTaggedAttr::Externally => {
                Ok(schemas::externally_tagged(name, self.type_schema(typ)?))
            }
            JsonTaggedAttr::Implicitly => self.value_schema(typ),
            JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently => {
                let content = (attrs.content_name(case_attrs), self.type_schema(typ)?);
                Ok(schemas::tagged(&attrs.tag, name, Some(content)))
            }
        }
    }

    /// Generates the schema of a builtin with the given type arguments.
    fn builtin_schema(&mut self, builtin: ir::Builtin, args: &[ir::Type]) -> Result<SchemaObject> {
        if let Some(shape) = scalar_shape(builtin) {
            return Ok(from_runtime(&sidex::formats::json::schema(shape)));
        }
        match (builtin, args) {
            (ir::Builtin::Sequence, [element]) => {
                let element = self.type_schema(element)?;
                Ok(SchemaObject::new()
                    .with_allowed_types(Some(Type::Array.into()))
                    .with_array_keywords(Box::new(
                        ArrayKeywords::new().with_items(Some(Box::new(element.into()))),
                    )))
            }
            (ir::Builtin::Map, [key, value]) => {
                let value = self.type_schema(value)?;
                let mut keywords =
                    ObjectKeywords::new().with_additional_properties(Some(Box::new(value.into())));
                if let Some(key) = self.map_key_schema(key) {
                    keywords.set_property_names(Some(Box::new(key.into())));
                }
                Ok(schemas::object(keywords))
            }
            _ => Ok(SchemaObject::new()),
        }
    }

    /// Generates the schema of a map key, looking through aliases and wrappers.
    /// Returns `None` if all strings are valid keys.
    fn map_key_schema(&self, typ: &ir::Type) -> Option<SchemaObject> {
        let ir::TypeKind::Instance(instance) = &typ.kind else {
            return None;
        };
        let def = &self.unit[instance.def];
        if let Some(builtin) = self.unit.builtin(def) {
            return sidex::formats::json::map_key_schema(scalar_shape(builtin)?)
                .as_ref()
                .map(from_runtime);
        }
        match &def.kind {
            ir::DefKind::TypeAlias(alias) => {
                self.map_key_schema(&alias.aliased.substitute(&instance.subst))
            }
            ir::DefKind::WrapperType(wrapper) => {
                self.map_key_schema(&wrapper.wrapped.substitute(&instance.subst))
            }
            _ => None,
        }
    }

    /// Name of the definition for an instance, for example,
    /// `bundle.schema.Page--bundle.schema.User`.
    fn instance_name(&self, instance: &ir::InstanceType) -> String {
        let path = self.unit.def_path(&self.unit[instance.def]);
        let mut name = format!("{}.{}.{}", path.bundle, path.schema, path.def);
        for arg in &instance.subst {
            name.push_str("--");
            if let ir::TypeKind::Instance(arg) = &arg.kind {
                name.push_str(&self.instance_name(arg));
            }
        }
        name
    }
}

/// Generates the schema for the values of the given JSON types.
fn json_type_schema(union: &JsonUnionType) -> SchemaObject {
    if union.types.contains(&JsonType::Any) {
        return SchemaObject::new();
    }
    let types = [
        (JsonType::String, Type::String),
        (JsonType::Number, Type::Number),
        (JsonType::Boolean, Type::Boolean),
        (JsonType::Object, Type::Object),
        (JsonType::Array, Type::Array),
        (JsonType::Null, Type::Null),
    ];
    let mut types = types
        .into_iter()
        .filter_map(|(json_type, typ)| union.types.contains(&json_type).then_some(typ))
        .collect::<Vec<_>>();
    SchemaObject::new().with_allowed_types(Some(if types.len() == 1 {
        MaybeArray::Single(types.remove(0))
    } else {
        MaybeArray::Array(types)
    }))
}

/// Converts a schema generated by the runtime, so that generated and runtime
/// schemas of builtins agree.
fn from_runtime(schema: &JsonValue) -> SchemaObject {
    sidex::formats::json::from_value_strict(schema)
        .expect("schemas of builtins only use supported keywords")
}

/// The runtime shape of a builtin without type arguments.
fn scalar_shape(builtin: ir::Builtin) -> Option<&'static sidex::Shape> {
    Some(match builtin {
        ir::Builtin::String => String::SHAPE,
        ir::Builtin::Bytes => sidex::types::Bytes::SHAPE,
        ir::Builtin::I8 => i8::SHAPE,
        ir::Builtin::I16 => i16::SHAPE,
        ir::Builtin::I32 => i32::SHAPE,
        ir::Builtin::I64 => i64::SHAPE,
        ir::Builtin::U8 => u8::SHAPE,
        ir::Builtin::U16 => u16::SHAPE,
        ir::Builtin::U32 => u32::SHAPE,
        ir::Builtin::U64 => u64::SHAPE,
        ir::Builtin::Idx => usize::SHAPE,
        ir::Builtin::F32 => f32::SHAPE,
        ir::Builtin::F64 => f64::SHAPE,
        ir::Builtin::Bool => bool::SHAPE,
        ir::Builtin::Uuid => sidex::types::Uuid::SHAPE,
        ir::Builtin::Timestamp => sidex::types::Timestamp::SHAPE,
        ir::Builtin::Date => sidex::types::Date::SHAPE,
        ir::Builtin::Json => JsonValue::SHAPE,
        ir::Builtin::Sequence | ir::Builtin::Map => return None,
    })
}
