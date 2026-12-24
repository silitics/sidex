//! Decoding of variants.

use super::Claimed;
use super::IndexFn;
use super::JsonDecoder;
use super::Unknown;
use super::missing_field;
use crate::decode::DecodeError;
use crate::decode::PathSegment;
use crate::formats::json::Tagging;
use crate::shape::CaseShape;
use crate::shape::Shape;
use crate::shape::VariantShape;
use crate::types::JsonValue;
use crate::types::Map;
use crate::types::Str;

/// Decoder of a variant, which selects a case and passes its payload to a callback.
pub(crate) struct VariantDecoder<'v, 'u> {
    value: &'v JsonValue,
    shape: &'static Shape,
    variant: &'static VariantShape,
    unknown: Unknown<'u>,
}

impl<'v, 'u> VariantDecoder<'v, 'u> {
    /// Fails if `shape` is not the shape of a variant.
    pub(crate) fn new(
        value: &'v JsonValue,
        shape: &'static Shape,
        unknown: Unknown<'u>,
    ) -> Result<Self, DecodeError> {
        let variant = shape
            .as_variant()
            .ok_or_else(|| DecodeError::new(format_args!("shape `{shape}` is not a variant")))?;
        Ok(Self {
            value,
            shape,
            variant,
            unknown,
        })
    }

    pub(crate) fn decode(&self, f: &mut IndexFn<'_>) -> Result<(), DecodeError> {
        match self.variant.json {
            Tagging::External => self.externally_tagged(f),
            Tagging::Implicit => self.implicitly_tagged(f),
            Tagging::Internal { tag, .. } | Tagging::Adjacent { tag, .. } => self.tagged(tag, f),
        }
    }

    fn externally_tagged(&self, f: &mut IndexFn<'_>) -> Result<(), DecodeError> {
        let selected = match self.value {
            JsonValue::String(name) => self.find_case(name).map(|case| (case, name, None)),
            JsonValue::Map(entries) if entries.len() == 1 => {
                let (name, payload) = entries.iter().next().expect("the map has one entry");
                self.find_case(name).map(|case| (case, name, Some(payload)))
            }
            value => {
                Err(DecodeError::unexpected(
                    value.kind(),
                    "a string or a map with a single entry",
                ))
            }
        };
        let ((index, case), name, payload) = match selected {
            Ok(selected) => selected,
            Err(error) => return self.fallback(Claimed::None, error, f),
        };
        match (case.payload, payload) {
            (None, None) => self.without_payload(index, f),
            (Some(_), Some(payload)) => self.payload(index, name, payload, f),
            (Some(_), None) => {
                Err(DecodeError::new(format_args!(
                    "case `{name}` requires a payload"
                )))
            }
            (None, Some(_)) => {
                Err(DecodeError::new(format_args!(
                    "case `{name}` has no payload and must be a string"
                )))
            }
        }
    }

    /// Decodes the first case in declaration order that matches, trying the fallback case
    /// last.
    fn implicitly_tagged(&self, f: &mut IndexFn<'_>) -> Result<(), DecodeError> {
        let mut failures = Vec::new();
        for (index, case) in self.variant.cases.iter().enumerate() {
            if case.json.fallback {
                continue;
            }
            if case.payload.is_none() {
                if self.value.as_str() == Some(case.json.name) {
                    return self.without_payload(index, f);
                }
                continue;
            }
            let mark = self.unknown.mark();
            match f(index, &mut JsonDecoder::new(self.value, self.unknown)) {
                Ok(()) => return Ok(()),
                Err(error) => {
                    // Unknown fields of cases that do not match are irrelevant.
                    self.unknown.discard(mark);
                    failures.push(format!("`{}`: {error}", case.json.name));
                }
            }
        }
        let error = DecodeError::new(format_args!(
            "no case of `{}` matches {} ({})",
            self.shape,
            self.value.kind(),
            failures.join("; ")
        ));
        self.fallback(Claimed::None, error, f)
    }

    /// Decodes an internally or adjacently tagged variant.
    fn tagged(&self, tag: &'static str, f: &mut IndexFn<'_>) -> Result<(), DecodeError> {
        let (entries, index, case) = match self.select_tagged(tag) {
            Ok(selected) => selected,
            // The tag is not an unknown field of a fallback record.
            Err(error) => return self.fallback(Claimed::Tag(tag), error, f),
        };
        let Some(payload) = case.payload else {
            return self.without_payload(index, f);
        };
        match case.json.content_field(self.variant.json, payload()) {
            Some(content) => {
                let payload = entries.get(content).ok_or_else(|| missing_field(content))?;
                self.payload(index, &Str::from_static(content), payload, f)
            }
            // The record's fields share the map with the tag.
            None => {
                let mut decoder = JsonDecoder {
                    claimed: Claimed::Tag(tag),
                    ..JsonDecoder::new(self.value, self.unknown)
                };
                f(index, &mut decoder)
            }
        }
    }

    /// Selects the case named by the tag of an internally or adjacently tagged variant
    /// and returns it with the map holding the tag.
    fn select_tagged(
        &self,
        tag: &'static str,
    ) -> Result<(&'v Map<Str, JsonValue>, usize, &'static CaseShape), DecodeError> {
        let JsonValue::Map(entries) = self.value else {
            return Err(DecodeError::unexpected(self.value.kind(), "a map"));
        };
        let selected = match entries.get(tag) {
            Some(JsonValue::String(name)) => self.find_case(name),
            Some(other) => Err(DecodeError::unexpected(other.kind(), "a string")),
            None => return Err(missing_field(tag)),
        };
        let (index, case) =
            selected.map_err(|error| error.within(PathSegment::Key(Str::from_static(tag))))?;
        Ok((entries, index, case))
    }

    /// Decodes the entire value as the payload of the variant's fallback case.
    ///
    /// Returns `error`, the reason why the value selects no other case, if there is no
    /// fallback case.
    fn fallback(
        &self,
        claimed: Claimed,
        error: DecodeError,
        f: &mut IndexFn<'_>,
    ) -> Result<(), DecodeError> {
        let mut cases = self.variant.cases.iter().enumerate();
        let Some((index, case)) = cases.find(|(_, case)| case.json.fallback) else {
            return Err(error);
        };
        let mut decoder = JsonDecoder {
            claimed,
            ..JsonDecoder::new(self.value, self.unknown)
        };
        f(index, &mut decoder).map_err(|failure| {
            DecodeError::new(format_args!(
                "{error}, and fallback case `{}` does not match: {failure}",
                case.name
            ))
        })
    }

    fn without_payload(&self, index: usize, f: &mut IndexFn<'_>) -> Result<(), DecodeError> {
        f(index, &mut JsonDecoder::new(&JsonValue::Null, self.unknown))
    }

    /// Decodes the payload in the field called `name`.
    fn payload(
        &self,
        index: usize,
        name: &Str,
        payload: &JsonValue,
        f: &mut IndexFn<'_>,
    ) -> Result<(), DecodeError> {
        self.unknown.nested(PathSegment::Key(name.clone()), || {
            f(index, &mut JsonDecoder::new(payload, self.unknown))
        })
    }

    /// Finds the case with the given JSON name. Fallback cases have no JSON name.
    fn find_case(&self, name: &str) -> Result<(usize, &'static CaseShape), DecodeError> {
        let mut cases = self.variant.cases.iter().enumerate();
        cases
            .find(|(_, case)| !case.json.fallback && case.json.name == name)
            .ok_or_else(|| {
                DecodeError::new(format_args!("unknown case `{name}` of `{}`", self.shape))
            })
    }
}
