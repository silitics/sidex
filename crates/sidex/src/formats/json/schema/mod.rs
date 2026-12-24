//! JSON Schemas of the JSON representation.

#[cfg(feature = "schemars-1")]
pub use self::schemars::schemars_schema;
use super::Tagging;
use super::Type;
use crate::Shape;
use crate::shape::RecordShape;
use crate::shape::Scalar;
use crate::shape::ShapeKind;
use crate::shape::VariantShape;
use crate::shape::stability::Stability;
use crate::types::JsonValue;
use crate::types::Map;
use crate::types::Str;

#[cfg(feature = "schemars-1")]
mod schemars;

/// Pattern of signed integers represented as strings.
const SIGNED_PATTERN: &str = "^-?[0-9]+$";
/// Pattern of unsigned integers represented as strings.
const UNSIGNED_PATTERN: &str = "^[0-9]+$";

/// Returns a JSON Schema describing the JSON representation of values of the
/// shape.
///
/// The schema follows JSON Schema 2020-12. Records and variants are defined in
/// `$defs` and referenced, so that recursive types have finite schemas. The
/// root is also described in place.
///
/// ```
/// use sidex::Shaped;
///
/// let schema = sidex::formats::json::schema(<Vec<u64>>::SHAPE);
/// assert_eq!(schema.get("type"), Some(&"array".into()));
/// ```
pub fn schema(shape: &'static Shape) -> JsonValue {
    let mut builder = Builder::default();
    let mut schema = builder.describe(shape);
    while let Some(shape) = builder.pending.pop() {
        builder.define(shape);
    }
    if !builder.defs.is_empty()
        && let JsonValue::Map(entries) = &mut schema
    {
        entries.insert("$defs".into(), JsonValue::Map(builder.defs));
    }
    schema
}

/// Returns simple decimal-string constraints for integer map keys.
///
/// Returns `None` for other key types. Wrappers use their inner type.
pub fn map_key_schema(shape: &'static Shape) -> Option<JsonValue> {
    let pattern = match shape.kind {
        ShapeKind::Scalar(Scalar::I8 | Scalar::I16 | Scalar::I32 | Scalar::I64) => SIGNED_PATTERN,
        ShapeKind::Scalar(Scalar::U8 | Scalar::U16 | Scalar::U32 | Scalar::U64 | Scalar::Idx) => {
            UNSIGNED_PATTERN
        }
        ShapeKind::Wrapper(inner) => return map_key_schema(inner()),
        _ => return None,
    };
    Some(object([("pattern", pattern.into())]))
}

/// Builds a schema and its definitions.
#[derive(Default)]
struct Builder {
    defs: Map<Str, JsonValue>,
    /// Names of the shapes being described, from the outermost to the innermost.
    active: Vec<String>,
    /// Shapes that need a definition because they refer to themselves.
    pending: Vec<&'static Shape>,
}

impl Builder {
    /// Returns a schema for values of the shape, referencing definitions of
    /// records and variants.
    fn schema(&mut self, shape: &'static Shape) -> JsonValue {
        let name = shape.to_string();
        if self.active.contains(&name) {
            self.pending.push(shape);
        } else if matches!(shape.kind, ShapeKind::Record(_) | ShapeKind::Variant(_)) {
            self.define(shape);
        } else {
            return self.describe(shape);
        }
        object([("$ref", format!("#/$defs/{}", escape(&name)).into())])
    }

    /// Adds a definition of the shape, unless there is one.
    fn define(&mut self, shape: &'static Shape) {
        let name = shape.to_string();
        if !self.defs.contains_key(name.as_str()) {
            let definition = self.describe(shape);
            self.defs.insert(name.into(), definition);
        }
    }

    /// Returns a schema describing the shape in place.
    fn describe(&mut self, shape: &'static Shape) -> JsonValue {
        self.active.push(shape.to_string());
        let mut schema = match &shape.kind {
            ShapeKind::Scalar(scalar) => scalar_schema(*scalar),
            ShapeKind::Sequence(item) => {
                object([("type", "array".into()), ("items", self.schema(item()))])
            }
            ShapeKind::Map(key, value) => {
                let mut entries = Map::from_iter([
                    ("type".into(), "object".into()),
                    ("additionalProperties".into(), self.schema(value())),
                ]);
                if let Some(key_schema) = map_key_schema(key()) {
                    entries.insert("propertyNames".into(), key_schema);
                }
                JsonValue::Map(entries)
            }
            ShapeKind::Record(record) => self.record(record),
            ShapeKind::Variant(variant) => self.variant(variant),
            ShapeKind::Wrapper(inner) => self.schema(inner()),
            ShapeKind::Opaque(opaque) => {
                match opaque.json.types {
                    Some(types) => {
                        object([(
                            "type",
                            JsonValue::from(
                                types.iter().map(|ty| type_name(*ty)).collect::<Vec<_>>(),
                            ),
                        )])
                    }
                    None => object([]),
                }
            }
            ShapeKind::Json => object([]),
        };
        self.active.pop();
        annotate(&mut schema, shape.docs, &shape.stability);
        schema
    }

    /// Returns an object schema for the fields of the record.
    fn record(&mut self, record: &'static RecordShape) -> JsonValue {
        let mut properties = Map::new();
        let mut required = Vec::new();
        self.fields(record, &mut properties, &mut required);
        let mut schema = object([("type", "object".into()), ("properties", properties.into())]);
        if !required.is_empty()
            && let JsonValue::Map(entries) = &mut schema
        {
            entries.insert("required".into(), required.into());
        }
        schema
    }

    /// Collects the properties of the record's fields, merging inline records.
    fn fields(
        &mut self,
        record: &'static RecordShape,
        properties: &mut Map<Str, JsonValue>,
        required: &mut Vec<JsonValue>,
    ) {
        for field in record.fields {
            let shape = (field.shape)();
            if field.json.inline
                && let Some(inner) = shape.unwrapped().as_record()
            {
                self.fields(inner, properties, required);
                continue;
            }
            let mut property = self.schema(shape);
            annotate(&mut property, field.docs, &field.stability);
            properties.insert(field.json.name.into(), property);
            if !field.optional {
                required.push(field.json.name.into());
            }
        }
    }

    /// Returns a schema combining the cases and, as an alternative to them, the
    /// fallback case's payload.
    fn variant(&mut self, variant: &'static VariantShape) -> JsonValue {
        let mut alternatives = Vec::new();
        let mut fallback = None;
        for case in variant.cases {
            let name = JsonValue::from(case.json.name);
            let mut alternative = match (variant.json, case.payload) {
                (_, Some(payload)) if case.json.fallback => self.schema(payload()),
                (Tagging::External | Tagging::Implicit, None) => object([("const", name)]),
                (Tagging::External, Some(payload)) => {
                    object([
                        ("type", "object".into()),
                        (
                            "properties",
                            JsonValue::from_iter([(case.json.name, self.schema(payload()))]),
                        ),
                        ("required", JsonValue::from(vec![name])),
                        ("additionalProperties", false.into()),
                    ])
                }
                (Tagging::Implicit, Some(payload)) => self.schema(payload()),
                (Tagging::Internal { tag, .. } | Tagging::Adjacent { tag, .. }, payload) => {
                    let mut properties = Map::new();
                    let mut required = vec![JsonValue::from(tag)];
                    properties.insert(tag.into(), object([("const", name)]));
                    if let Some(payload) = payload {
                        let payload = payload();
                        match case.json.content_field(variant.json, payload) {
                            Some(content) => {
                                properties.insert(content.into(), self.schema(payload));
                                required.push(content.into());
                            }
                            None => {
                                let record = payload.as_record().expect("only records are merged");
                                self.fields(record, &mut properties, &mut required);
                            }
                        }
                    }
                    object([
                        ("type", "object".into()),
                        ("properties", properties.into()),
                        ("required", required.into()),
                    ])
                }
            };
            annotate(&mut alternative, case.docs, &case.stability);
            if case.json.fallback {
                fallback = Some(alternative);
            } else {
                alternatives.push(alternative);
            }
        }
        let combinator = match variant.json {
            // Decoding takes the first case that matches.
            Tagging::Implicit => "anyOf",
            _ => "oneOf",
        };
        if alternatives.is_empty() {
            // Without cases, no value is valid.
            return fallback.unwrap_or_else(|| object([("not", object([]))]));
        }
        let known = object([(combinator, alternatives.into())]);
        match fallback {
            // Values of other cases may also match the fallback's payload.
            Some(fallback) => object([("anyOf", JsonValue::from(vec![known, fallback]))]),
            None => known,
        }
    }
}

/// Adds the documentation and the deprecation of an item to its schema.
fn annotate(schema: &mut JsonValue, docs: Option<&'static str>, stability: &Stability) {
    let JsonValue::Map(entries) = schema else {
        return;
    };
    if let Some(docs) = docs {
        entries.insert("description".into(), docs.trim().into());
    }
    if stability.deprecated.is_some() {
        entries.insert("deprecated".into(), true.into());
    }
}

/// Returns the schema of a scalar.
fn scalar_schema(scalar: Scalar) -> JsonValue {
    match scalar {
        Scalar::Bool => object([("type", "boolean".into())]),
        Scalar::I8 => integer(None, i8::MIN, i8::MAX),
        Scalar::I16 => integer(None, i16::MIN, i16::MAX),
        Scalar::I32 => integer(Some("int32"), i32::MIN, i32::MAX),
        Scalar::U8 => integer(None, u8::MIN, u8::MAX),
        Scalar::U16 => integer(None, u16::MIN, u16::MAX),
        Scalar::U32 => integer(Some("uint32"), u32::MIN, u32::MAX),
        Scalar::Idx => object([("type", "integer".into()), ("minimum", 0.into())]),
        // Integers, or decimal strings beyond 2^53 - 1.
        Scalar::I64 => {
            object([
                ("type", types(["integer", "string"])),
                ("format", "int64".into()),
                ("pattern", SIGNED_PATTERN.into()),
            ])
        }
        Scalar::U64 => {
            object([
                ("type", types(["integer", "string"])),
                ("format", "uint64".into()),
                ("minimum", 0.into()),
                ("pattern", UNSIGNED_PATTERN.into()),
            ])
        }
        // Non-finite floats are strings.
        Scalar::F32 | Scalar::F64 => {
            object([
                ("type", types(["number", "string"])),
                ("pattern", "^(NaN|[+-]?Infinity)$".into()),
            ])
        }
        Scalar::String => object([("type", "string".into())]),
        Scalar::Bytes => {
            object([
                ("type", "string".into()),
                ("contentEncoding", "base64".into()),
            ])
        }
        Scalar::Uuid => string("uuid"),
        Scalar::Timestamp => string("date-time"),
        Scalar::Date => string("date"),
    }
}

/// Returns the schema of an integer that is always a number.
fn integer<T: Into<JsonValue>>(format: Option<&str>, min: T, max: T) -> JsonValue {
    let mut entries = Map::from_iter([(Str::from("type"), JsonValue::from("integer"))]);
    if let Some(format) = format {
        entries.insert("format".into(), format.into());
    }
    entries.insert("minimum".into(), min.into());
    entries.insert("maximum".into(), max.into());
    entries.into()
}

/// Returns the schema of a string with the given format.
fn string(format: &str) -> JsonValue {
    object([("type", "string".into()), ("format", format.into())])
}

fn types<const N: usize>(names: [&str; N]) -> JsonValue {
    JsonValue::from(names.map(JsonValue::from).to_vec())
}

/// Returns the name of a JSON type in JSON Schema.
fn type_name(ty: Type) -> JsonValue {
    match ty {
        Type::Null => "null",
        Type::Boolean => "boolean",
        Type::Number => "number",
        Type::String => "string",
        Type::Array => "array",
        Type::Object => "object",
    }
    .into()
}

/// Creates an object schema from entries.
fn object<const N: usize>(entries: [(&str, JsonValue); N]) -> JsonValue {
    JsonValue::from_iter(entries)
}

/// Escapes a definition name for use in a JSON pointer.
fn escape(name: &str) -> String {
    name.replace('~', "~0").replace('/', "~1")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Shaped;

    /// Scalars describe their canonical representation.
    #[test]
    fn scalars() {
        assert_eq!(
            schema(u64::SHAPE).get("pattern"),
            Some(&JsonValue::from("^[0-9]+$"))
        );
        assert_eq!(
            schema(u8::SHAPE).get("maximum"),
            Some(&JsonValue::from(255))
        );
        assert_eq!(
            schema(<Vec<String>>::SHAPE),
            JsonValue::from_iter([
                ("type", JsonValue::from("array")),
                ("items", JsonValue::from_iter([("type", "string")])),
            ])
        );
    }
}
