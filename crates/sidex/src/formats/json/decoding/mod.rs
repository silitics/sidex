//! Decoding typed values from JSON values.

use std::str::FromStr;

use base64::Engine;

pub(crate) use self::unknown::Claimed;
pub(crate) use self::unknown::Unknown;
use self::variant::VariantDecoder;
use crate::decode::DecodeError;
use crate::decode::Decoder;
use crate::decode::PathSegment;
use crate::formats::json::repr::BASE64;
use crate::formats::json::repr::parse_non_finite;
use crate::shape::Shape;
use crate::types::Date;
use crate::types::JsonValue;
use crate::types::Str;
use crate::types::Timestamp;
use crate::types::Uuid;

mod unknown;
mod variant;

/// Callback receiving the index of a field or case and its decoder.
pub(crate) type IndexFn<'f> = dyn FnMut(usize, &mut dyn Decoder) -> Result<(), DecodeError> + 'f;

/// [`Decoder`] reading the JSON representation from a JSON value.
pub(crate) struct JsonDecoder<'v, 'u> {
    item: Item<'v>,
    /// Handling of fields unknown to records.
    unknown: Unknown<'u>,
    /// Keys of the item, if it is a map, that belong to someone else.
    claimed: Claimed,
}

/// Item to decode.
#[derive(Clone, Copy)]
enum Item<'v> {
    /// Value.
    Value(&'v JsonValue),
    /// Key of a map, which represents integers as strings.
    Key(&'v str),
}

impl<'v, 'u> JsonDecoder<'v, 'u> {
    pub(crate) fn new(value: &'v JsonValue, unknown: Unknown<'u>) -> Self {
        Self {
            item: Item::Value(value),
            unknown,
            claimed: Claimed::None,
        }
    }

    fn key(key: &'v str) -> Self {
        Self {
            item: Item::Key(key),
            unknown: Unknown::Ignore,
            claimed: Claimed::None,
        }
    }

    /// Returns a decoder for a nested value.
    fn child<'c>(&self, value: &'c JsonValue) -> JsonDecoder<'c, 'u> {
        JsonDecoder::new(value, self.unknown)
    }

    /// Returns the item if it is a value.
    fn as_value(&self) -> Option<&'v JsonValue> {
        match self.item {
            Item::Value(value) => Some(value),
            Item::Key(_) => None,
        }
    }

    /// Returns the text of the item if it is a string.
    fn text(&self) -> Option<&'v str> {
        match self.item {
            Item::Value(JsonValue::String(text)) => Some(text),
            Item::Key(text) => Some(text),
            Item::Value(_) => None,
        }
    }

    fn unexpected(&self, expected: &str) -> DecodeError {
        let found = match self.item {
            Item::Value(value) => value.kind(),
            Item::Key(_) => "a string",
        };
        DecodeError::unexpected(found, expected)
    }

    /// Decodes an integer, which is also accepted as a decimal string if
    /// `from_string` is set or the item is a key.
    fn int<T: TryFrom<i128> + FromStr>(
        &self,
        expected: &'static str,
        from_string: bool,
    ) -> Result<T, DecodeError> {
        match self.item {
            Item::Value(JsonValue::Number(number)) => {
                number
                    .as_i128()
                    .and_then(|value| T::try_from(value).ok())
                    .ok_or_else(|| DecodeError::unexpected(&format!("`{number}`"), expected))
            }
            Item::Value(JsonValue::String(text)) if from_string => parse(text, expected),
            Item::Key(text) => parse(text, expected),
            _ => Err(self.unexpected(expected)),
        }
    }

    fn float(&self) -> Result<f64, DecodeError> {
        const EXPECTED: &str = "a number or one of `NaN`, `+Infinity`, and `-Infinity`";

        match self.item {
            // Precision loss is inherent to floats.
            Item::Value(JsonValue::Number(number)) => Ok(number.as_f64()),
            Item::Value(JsonValue::String(text)) => {
                parse_non_finite(text)
                    .ok_or_else(|| DecodeError::unexpected(&format!("`{text}`"), EXPECTED))
            }
            _ => Err(self.unexpected(EXPECTED)),
        }
    }

    /// Decodes a type from its text representation.
    fn parse<T: FromStr>(&self, expected: &'static str) -> Result<T, DecodeError> {
        match self.text() {
            Some(text) => parse(text, expected),
            None => Err(self.unexpected(expected)),
        }
    }
}

impl Decoder for JsonDecoder<'_, '_> {
    fn bool(&mut self) -> Result<bool, DecodeError> {
        match self.as_value() {
            Some(JsonValue::Bool(value)) => Ok(*value),
            _ => Err(self.unexpected("a boolean")),
        }
    }

    fn i8(&mut self) -> Result<i8, DecodeError> {
        self.int("an 8-bit signed integer", false)
    }

    fn i16(&mut self) -> Result<i16, DecodeError> {
        self.int("a 16-bit signed integer", false)
    }

    fn i32(&mut self) -> Result<i32, DecodeError> {
        self.int("a 32-bit signed integer", false)
    }

    fn i64(&mut self) -> Result<i64, DecodeError> {
        self.int("a 64-bit signed integer", true)
    }

    fn u8(&mut self) -> Result<u8, DecodeError> {
        self.int("an 8-bit unsigned integer", false)
    }

    fn u16(&mut self) -> Result<u16, DecodeError> {
        self.int("a 16-bit unsigned integer", false)
    }

    fn u32(&mut self) -> Result<u32, DecodeError> {
        self.int("a 32-bit unsigned integer", false)
    }

    fn u64(&mut self) -> Result<u64, DecodeError> {
        self.int("a 64-bit unsigned integer", true)
    }

    fn idx(&mut self) -> Result<usize, DecodeError> {
        self.int("an index", false)
    }

    fn f32(&mut self) -> Result<f32, DecodeError> {
        let value = self.float()?;
        let rounded = value as f32;
        if rounded.is_infinite() && value.is_finite() {
            return Err(self.unexpected("a number in the range of 32-bit floats"));
        }
        Ok(rounded)
    }

    fn f64(&mut self) -> Result<f64, DecodeError> {
        self.float()
    }

    fn string(&mut self) -> Result<String, DecodeError> {
        match self.text() {
            Some(text) => Ok(text.to_owned()),
            None => Err(self.unexpected("a string")),
        }
    }

    fn bytes(&mut self) -> Result<Vec<u8>, DecodeError> {
        const EXPECTED: &str = "a Base64 string";
        let text = self.text().ok_or_else(|| self.unexpected(EXPECTED))?;
        BASE64
            .decode(text)
            .map_err(|_| DecodeError::unexpected("invalid Base64", EXPECTED))
    }

    fn uuid(&mut self) -> Result<Uuid, DecodeError> {
        self.parse("a UUID")
    }

    fn timestamp(&mut self) -> Result<Timestamp, DecodeError> {
        self.parse("an RFC 3339 timestamp")
    }

    fn date(&mut self) -> Result<Date, DecodeError> {
        self.parse("a date")
    }

    fn seq(
        &mut self,
        f: &mut dyn FnMut(&mut dyn Decoder) -> Result<(), DecodeError>,
    ) -> Result<(), DecodeError> {
        let Some(JsonValue::Seq(items)) = self.as_value() else {
            return Err(self.unexpected("a sequence"));
        };
        for (index, item) in items.iter().enumerate() {
            self.unknown
                .nested(PathSegment::Index(index), || f(&mut self.child(item)))?;
        }
        Ok(())
    }

    fn map(
        &mut self,
        f: &mut dyn FnMut(&mut dyn Decoder, &mut dyn Decoder) -> Result<(), DecodeError>,
    ) -> Result<(), DecodeError> {
        let Some(JsonValue::Map(entries)) = self.as_value() else {
            return Err(self.unexpected("a map"));
        };
        for (key, value) in entries {
            self.unknown.nested(PathSegment::Key(key.clone()), || {
                f(&mut JsonDecoder::key(key), &mut self.child(value))
            })?;
        }
        Ok(())
    }

    fn record(&mut self, shape: &'static Shape, f: &mut IndexFn<'_>) -> Result<(), DecodeError> {
        let record = shape
            .as_record()
            .ok_or_else(|| DecodeError::new(format_args!("shape `{shape}` is not a record")))?;
        let Some(map @ JsonValue::Map(entries)) = self.as_value() else {
            return Err(self.unexpected("a map"));
        };
        for (index, field) in record.fields.iter().enumerate() {
            // Inline fields read their fields from the same map.
            if field.json.inline {
                let mut decoder = JsonDecoder {
                    claimed: Claimed::All,
                    ..self.child(map)
                };
                f(index, &mut decoder)?;
                continue;
            }
            let keys = std::iter::once(field.json.name).chain(field.json.aliases.iter().copied());
            let mut present = keys.filter_map(|key| entries.get(key).map(|value| (key, value)));
            let entry = present.next();
            if present.next().is_some() {
                return Err(DecodeError::new(format_args!(
                    "duplicate field `{}`",
                    field.json.name
                )));
            }
            let name = entry.map_or(field.json.name, |(key, _)| key);
            match entry.map(|(_, value)| value) {
                // Like Serde's `Option`, `null` is absent, also if the type admits
                // `null`. Many languages cannot tell the two apart.
                None | Some(JsonValue::Null) if field.optional => {}
                None => return Err(missing_field(name)),
                Some(value) => {
                    self.unknown
                        .nested(PathSegment::Key(Str::from_static(name)), || {
                            f(index, &mut self.child(value))
                        })?
                }
            }
        }
        self.unknown.check(entries, record, self.claimed)
    }

    fn variant(&mut self, shape: &'static Shape, f: &mut IndexFn<'_>) -> Result<(), DecodeError> {
        let value = self
            .as_value()
            .ok_or_else(|| self.unexpected("a variant"))?;
        VariantDecoder::new(value, shape, self.unknown)?.decode(f)
    }

    fn json(&mut self) -> Result<JsonValue, DecodeError> {
        Ok(match self.item {
            Item::Value(value) => value.clone(),
            Item::Key(key) => JsonValue::String(key.into()),
        })
    }
}

fn parse<T: FromStr>(text: &str, expected: &'static str) -> Result<T, DecodeError> {
    text.parse()
        .map_err(|_| DecodeError::unexpected(&format!("`{text}`"), expected))
}

pub(crate) fn missing_field(name: &str) -> DecodeError {
    DecodeError::new(format_args!("missing field `{name}`"))
}
