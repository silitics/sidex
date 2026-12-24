//! JSON types of opaque types, as written in `#[json(type = "...")]`.
//!
//! [`JsonUnionType`] is the parsed form of the attribute. Generators that only
//! distinguish single types from everything else use
//! [`JsonUnionType::classify`].

use std::collections::BTreeSet;
use std::str::FromStr;

use sidex_diagnostics::Diagnostic;

/// A primitive JSON type tag.
///
/// Generated unions list their members in the order of the variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum JsonType {
    /// JSON null type.
    Null,
    /// JSON boolean type.
    Boolean,
    /// JSON number type.
    Number,
    /// JSON string type.
    String,
    /// JSON array type.
    Array,
    /// JSON object type.
    Object,
    /// JSON any type.
    Any,
}

impl FromStr for JsonType {
    type Err = Box<Diagnostic>;

    fn from_str(string: &str) -> Result<Self, Self::Err> {
        match string {
            "number" => Ok(Self::Number),
            "boolean" => Ok(Self::Boolean),
            "string" => Ok(Self::String),
            "null" => Ok(Self::Null),
            "object" => Ok(Self::Object),
            "array" => Ok(Self::Array),
            "any" => Ok(Self::Any),
            _ => Err(Box::new(Diagnostic::error(format!(
                "`{string}` is not a valid JSON type."
            ))
            .with_help(
                "A JSON type must be either `number`, `boolean`, `string`, `null`, `object`, `array`, or `any`."
            ))),
        }
    }
}

/// A union of JSON types, parsed from a `|`-separated source string.
#[derive(Debug, Clone)]
pub struct JsonUnionType {
    /// The constituent JSON types.
    pub types: BTreeSet<JsonType>,
}

impl JsonUnionType {
    /// Creates a union with a single constituent.
    pub fn single(typ: JsonType) -> Self {
        Self {
            types: BTreeSet::from([typ]),
        }
    }

    /// Classifies the union by whether a language can represent it with the
    /// native equivalent of a single JSON type.
    pub fn classify(&self) -> JsonShape {
        if self.types.contains(&JsonType::Any) {
            return JsonShape::Other;
        }
        let types = self.types.iter().copied().collect::<Vec<_>>();
        match types[..] {
            [typ] => JsonShape::Single(typ),
            [JsonType::Null, typ] => JsonShape::NullableSingle(typ),
            _ => JsonShape::Other,
        }
    }
}

impl FromStr for JsonUnionType {
    type Err = Box<Diagnostic>;

    fn from_str(string: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            types: string
                .split('|')
                .map(|typ| typ.trim().parse())
                .collect::<Result<_, _>>()?,
        })
    }
}

/// A coarse classification of a [`JsonUnionType`].
///
/// The mapping of the [`JsonType`] to a native type is left to each generator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonShape {
    /// Exactly one constituent JSON type.
    Single(JsonType),
    /// Exactly two constituent types, one of which is [`JsonType::Null`].
    NullableSingle(JsonType),
    /// Any other union, best represented by the untyped JSON value of the
    /// language.
    Other,
}
