//! Reading JSON values with the shape as a hint for the deserializer.

use std::fmt;

use ::serde::Deserializer;
use ::serde::de::DeserializeSeed;
use ::serde::de::MapAccess;
use ::serde::de::SeqAccess;
use ::serde::de::Visitor;

use crate::Shape;
use crate::formats::json::text::DeserializeValue;
use crate::formats::json::text::ValueVisitor;
use crate::formats::json::text::capacity;
use crate::shape::FieldShape;
use crate::shape::RecordShape;
use crate::shape::Scalar;
use crate::shape::ShapeKind;
use crate::types::JsonValue;
use crate::types::Map;
use crate::types::Str;

/// Reads a JSON value, using the shape as a hint for the deserializer.
pub(crate) struct Guided(pub(crate) &'static Shape);

impl<'de> DeserializeSeed<'de> for Guided {
    type Value = JsonValue;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<JsonValue, D::Error> {
        match &self.0.kind {
            ShapeKind::Scalar(scalar) => {
                match scalar {
                    Scalar::Bool => deserializer.deserialize_bool(ValueVisitor),
                    Scalar::I8 | Scalar::I16 | Scalar::I32 => {
                        deserializer.deserialize_i64(ValueVisitor)
                    }
                    Scalar::U8 | Scalar::U16 | Scalar::U32 | Scalar::Idx => {
                        deserializer.deserialize_u64(ValueVisitor)
                    }
                    Scalar::String | Scalar::Uuid | Scalar::Timestamp | Scalar::Date => {
                        deserializer.deserialize_string(ValueVisitor)
                    }
                    // Their representations are numbers or strings.
                    Scalar::I64 | Scalar::U64 | Scalar::F32 | Scalar::F64 | Scalar::Bytes => {
                        deserializer.deserialize_any(ValueVisitor)
                    }
                }
            }
            ShapeKind::Sequence(item) => deserializer.deserialize_seq(Items(item())),
            ShapeKind::Map(_, value) => deserializer.deserialize_map(Entries::Map(value())),
            ShapeKind::Record(record) => deserializer.deserialize_map(Entries::Record(record)),
            ShapeKind::Wrapper(inner) => Guided(inner()).deserialize(deserializer),
            ShapeKind::Variant(_) | ShapeKind::Opaque(_) | ShapeKind::Json => {
                deserializer.deserialize_any(ValueVisitor)
            }
        }
    }
}

/// Reads an optional field, whose absence `null` may represent.
struct Optional(&'static Shape);

impl<'de> DeserializeSeed<'de> for Optional {
    type Value = JsonValue;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<JsonValue, D::Error> {
        deserializer.deserialize_option(self)
    }
}

impl<'de> Visitor<'de> for Optional {
    type Value = JsonValue;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "an optional value of `{}`", self.0)
    }

    fn visit_none<E>(self) -> Result<JsonValue, E> {
        Ok(JsonValue::Null)
    }

    fn visit_unit<E>(self) -> Result<JsonValue, E> {
        Ok(JsonValue::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<JsonValue, D::Error> {
        Guided(self.0).deserialize(deserializer)
    }
}

/// Reads the items of a sequence.
struct Items(&'static Shape);

impl<'de> Visitor<'de> for Items {
    type Value = JsonValue;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "a sequence of `{}`", self.0)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<JsonValue, A::Error> {
        let mut items = Vec::with_capacity(capacity(seq.size_hint()));
        while let Some(item) = seq.next_element_seed(Guided(self.0))? {
            items.push(item);
        }
        Ok(JsonValue::Seq(items.into()))
    }
}

/// Reads the entries of a map or the fields of a record.
enum Entries {
    Map(&'static Shape),
    Record(&'static RecordShape),
}

impl<'de> Visitor<'de> for Entries {
    type Value = JsonValue;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a map")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<JsonValue, A::Error> {
        let mut entries = Map::with_capacity(capacity(map.size_hint()));
        while let Some(key) = map.next_key::<String>()? {
            let value = match &self {
                Entries::Map(value) => map.next_value_seed(Guided(value))?,
                Entries::Record(record) => {
                    match find_field(record, &key) {
                        Some(field) if field.optional => {
                            map.next_value_seed(Optional((field.shape)()))?
                        }
                        Some(field) => map.next_value_seed(Guided((field.shape)()))?,
                        // Unknown fields are kept, so that decoding can reject them.
                        None => map.next_value::<DeserializeValue>()?.0,
                    }
                }
            };
            entries.insert(Str::from(key), value);
        }
        Ok(JsonValue::Map(entries))
    }
}

/// Finds the field with the given JSON name, also among inline records.
fn find_field(record: &'static RecordShape, name: &str) -> Option<&'static FieldShape> {
    record.fields.iter().find_map(|field| {
        if field.json.inline {
            (field.shape)()
                .unwrapped()
                .as_record()
                .and_then(|inner| find_field(inner, name))
        } else {
            (field.json.name == name || field.json.aliases.contains(&name)).then_some(field)
        }
    })
}
