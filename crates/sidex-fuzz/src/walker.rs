//! Generation of values by walking over the definitions of the IR.

use serde_json::Map;
use serde_json::Value;
use sidex_attrs_json::JsonTaggedAttr;
use sidex_attrs_json::field_attrs;
use sidex_attrs_json::opaque_type_attrs;
use sidex_attrs_json::record_type_attrs;
use sidex_attrs_json::types::JsonType;
use sidex_attrs_json::types::JsonUnionType;
use sidex_attrs_json::variant_attrs;
use sidex_attrs_json::variant_type_attrs;
use sidex_diagnostics::Diagnostic;
use sidex_diagnostics::Result;
use sidex_ir as ir;

use crate::config::Config;
use crate::samples;
use crate::source::Source;

/// Generates a value of `typ` with the choices drawn from `source`.
///
/// Fails if a type has no values or invalid attributes.
pub fn generate(
    ir: &ir::Ir,
    typ: &ir::Type,
    source: &mut Source,
    config: &Config,
) -> Result<Value> {
    let mut walker = Walker {
        ir,
        config,
        source,
        depth: 0,
    };
    walker.value(typ)
}

struct Walker<'g> {
    ir: &'g ir::Ir,
    config: &'g Config,
    source: &'g mut Source,
    /// Number of values containing the current one.
    depth: usize,
}

impl Walker<'_> {
    /// Generates a value of the given type. Values of type variables are strings.
    fn value(&mut self, typ: &ir::Type) -> Result<Value> {
        let instance = match &typ.kind {
            ir::TypeKind::TypeVar(_) => {
                return Ok(self.json_value(&JsonUnionType::single(JsonType::String)));
            }
            ir::TypeKind::Instance(instance) => instance,
        };
        let args = &instance.subst;
        let def = &self.ir[instance.def];
        match &def.kind {
            ir::DefKind::TypeAlias(alias) => self.value(&alias.aliased.substitute(args)),
            ir::DefKind::WrapperType(wrapper) => self.value(&wrapper.wrapped.substitute(args)),
            ir::DefKind::OpaqueType(_) => {
                if let Some(builtin) = self.ir.builtin(def) {
                    return self.builtin(builtin, args);
                }
                let typ = opaque_type_attrs(def)?.typ;
                Ok(self.json_value(&typ.unwrap_or_else(|| JsonUnionType::single(JsonType::Any))))
            }
            ir::DefKind::RecordType(record) => {
                let mut fields = Map::new();
                self.fill_record(def, record, args, &mut fields)?;
                Ok(Value::Object(fields))
            }
            ir::DefKind::VariantType(variant) => self.variant(def, variant, args),
        }
    }

    /// Generates a value of a builtin with the given type arguments.
    fn builtin(&mut self, builtin: ir::Builtin, args: &[ir::Type]) -> Result<Value> {
        if let Some(value) = samples::builtin(builtin, self.source) {
            return Ok(value);
        }
        match (builtin, args) {
            (ir::Builtin::Sequence, [element]) => {
                let len = self.collection_len();
                self.nested(|walker| (0..len).map(|_| walker.value(element)).collect())
            }
            (ir::Builtin::Map, [key, value]) => {
                let len = self.collection_len();
                self.nested(|walker| {
                    let entries = (0..len)
                        .map(|_| Ok((walker.map_key(key)?, walker.value(value)?)))
                        .collect::<Result<Map<_, _>>>()?;
                    Ok(Value::Object(entries))
                })
            }
            _ => Ok(self.json_value(&JsonUnionType::single(JsonType::Any))),
        }
    }

    /// Generates a map key of the given type.
    fn map_key(&mut self, typ: &ir::Type) -> Result<String> {
        let value = match self.ir.type_def(typ).and_then(|def| self.ir.builtin(def)) {
            Some(ir::Builtin::String) | None => {
                let len = self.source.draw_len(self.config.max_string_len);
                return Ok(self.source.draw_ascii_string(len));
            }
            Some(_) => self.value(typ)?,
        };
        Ok(match value {
            Value::String(key) => key,
            value => value.to_string(),
        })
    }

    /// Generates a value of one of the given JSON types.
    fn json_value(&mut self, union: &JsonUnionType) -> Value {
        let types = union.types.iter().copied().collect::<Vec<_>>();
        match *self.source.draw_from(&types) {
            JsonType::String => samples::string(self.source).into(),
            JsonType::Number => samples::number(self.source).into(),
            JsonType::Boolean => samples::bool(self.source).into(),
            JsonType::Null => Value::Null,
            JsonType::Array => {
                let len = self.source.draw_len(self.config.max_collection_len);
                (0..len).map(|_| self.any_json_value()).collect()
            }
            JsonType::Object => {
                let len = self.source.draw_len(self.config.max_collection_len);
                let entries = (0..len)
                    .map(|_| {
                        let key = samples::string(self.source).to_owned();
                        (key, self.any_json_value())
                    })
                    .collect();
                Value::Object(entries)
            }
            JsonType::Any => self.any_json_value(),
        }
    }

    /// Generates a value of any JSON type.
    fn any_json_value(&mut self) -> Value {
        const TYPES: [JsonType; 6] = [
            JsonType::Null,
            JsonType::Boolean,
            JsonType::Number,
            JsonType::String,
            JsonType::Array,
            JsonType::Object,
        ];

        let types = if self.is_at_limit() {
            &TYPES[..4]
        } else {
            &TYPES
        };
        let typ = *self.source.draw_from(types);
        self.nested(|walker| walker.json_value(&JsonUnionType::single(typ)))
    }

    /// Generates the fields of the record `def` with the type arguments `args`
    /// and adds them to `out`.
    fn fill_record(
        &mut self,
        def: &ir::Def,
        record: &ir::RecordTypeDef,
        args: &[ir::Type],
        out: &mut Map<String, Value>,
    ) -> Result<()> {
        let attrs = record_type_attrs(def)?;
        self.nested(|walker| {
            for field in &record.fields {
                let field_attrs = field_attrs(field)?;
                let typ = field.typ.substitute(args);
                if field_attrs.inline {
                    walker.fill_inline(&typ, out)?;
                    continue;
                }
                if field.is_optional && (walker.is_at_limit() || !walker.source.draw_bool()) {
                    continue;
                }
                let value = walker.value(&typ)?;
                // Implementations treat `null` in place of an optional field as
                // absent, so it would not survive a round trip.
                if !(field.is_optional && value.is_null()) {
                    out.insert(attrs.field_name(field, &field_attrs), value);
                }
            }
            Ok(())
        })
    }

    /// Generates the fields of a type that is part of the surrounding object.
    fn fill_inline(&mut self, typ: &ir::Type, out: &mut Map<String, Value>) -> Result<()> {
        if let Some(instance) = self.ir.wrapped_record(typ)
            && let def = &self.ir[instance.def]
            && let ir::DefKind::RecordType(record) = &def.kind
        {
            return self.fill_record(def, record, &instance.subst, out);
        }
        Err(Box::new(Diagnostic::error(match self.ir.type_def(typ) {
            Some(def) => format!("cannot inline non-record type `{}`", def.name.as_str()),
            None => "cannot inline a type variable as a field".to_owned(),
        })))
    }

    /// Generates a value of the variant `def` with the type arguments `args`.
    fn variant(
        &mut self,
        def: &ir::Def,
        variant: &ir::VariantTypeDef,
        args: &[ir::Type],
    ) -> Result<Value> {
        let attrs = variant_type_attrs(def)?;
        let case = self.pick_case(def, variant)?;
        let case_attrs = variant_attrs(case)?;
        let name = attrs.variant_name(case, &case_attrs);
        let payload = case.typ.as_ref().map(|typ| typ.substitute(args));
        self.nested(|walker| {
            match (attrs.tagged, payload) {
                (_, Some(typ)) if case_attrs.fallback => walker.value(&typ),
                (JsonTaggedAttr::Externally | JsonTaggedAttr::Implicitly, None) => {
                    Ok(Value::String(name))
                }
                (JsonTaggedAttr::Externally, Some(typ)) => {
                    let payload = walker.value(&typ)?;
                    Ok(Value::Object(Map::from_iter([(name, payload)])))
                }
                (JsonTaggedAttr::Implicitly, Some(typ)) => walker.value(&typ),
                (JsonTaggedAttr::Internally | JsonTaggedAttr::Adjacently, payload) => {
                    let mut fields = Map::new();
                    fields.insert(attrs.tag.clone(), Value::String(name));
                    if let Some(typ) = payload {
                        let is_merged = attrs.tagged == JsonTaggedAttr::Internally
                            && case_attrs.content.is_none()
                            && walker.ir.record_type(&typ).is_some();
                        if is_merged {
                            walker.fill_inline(&typ, &mut fields)?;
                        } else {
                            let content = attrs.content_name(&case_attrs).to_owned();
                            fields.insert(content, walker.value(&typ)?);
                        }
                    }
                    Ok(Value::Object(fields))
                }
            }
        })
    }

    /// Picks a case of the variant `def`.
    ///
    /// Reading the value of a fallback case may yield another case, so the
    /// generator only picks it if there are no other cases.
    fn pick_case<'v>(
        &mut self,
        def: &ir::Def,
        variant: &'v ir::VariantTypeDef,
    ) -> Result<&'v ir::Variant> {
        let mut cases = Vec::new();
        for case in &variant.variants {
            if !variant_attrs(case)?.fallback {
                cases.push(case);
            }
        }
        if self.is_at_limit()
            && let Some(case) = cases.iter().find(|case| case.typ.is_none())
        {
            return Ok(case);
        }
        if !cases.is_empty() {
            return Ok(cases[self.source.draw_index(cases.len())]);
        }
        variant.variants.first().ok_or_else(|| {
            Box::new(Diagnostic::error(format!(
                "variant type `{}` has no cases",
                def.name.as_str()
            )))
        })
    }

    /// Draws the number of elements of a sequence or map.
    fn collection_len(&mut self) -> usize {
        if self.is_at_limit() {
            0
        } else {
            self.source.draw_len(self.config.max_collection_len)
        }
    }

    fn is_at_limit(&self) -> bool {
        self.depth >= self.config.max_depth
    }

    /// Runs `generate` for the contents of the current value.
    fn nested<T>(&mut self, generate: impl FnOnce(&mut Self) -> T) -> T {
        self.depth += 1;
        let result = generate(self);
        self.depth -= 1;
        result
    }
}
