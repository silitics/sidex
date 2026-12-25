//! Handling of fields that records do not have.

use std::cell::RefCell;

use crate::decode::DecodeError;
use crate::decode::Path;
use crate::decode::PathSegment;
use crate::shape::RecordShape;
use crate::types::JsonValue;
use crate::types::Map;
use crate::types::Str;

/// Handling of fields unknown to records.
#[derive(Clone, Copy)]
pub(crate) enum Unknown<'u> {
    /// Ignore unknown fields.
    Ignore,
    /// Reject unknown fields.
    Reject,
    /// Collect the paths of unknown fields.
    Collect(&'u RefCell<Vec<Path>>),
}

/// Keys of a map that do not belong to the record decoded from it.
#[derive(Clone, Copy)]
pub(crate) enum Claimed {
    /// All keys belong to the record.
    None,
    /// The tag of an internally tagged variant shares the map.
    Tag(&'static str),
    /// The map belongs to an enclosing record, which checks its keys.
    All,
}

impl Unknown<'_> {
    /// Handles the keys in `entries` that are neither fields of `record` nor claimed.
    pub(crate) fn check(
        self,
        entries: &Map<Str, JsonValue>,
        record: &RecordShape,
        claimed: Claimed,
    ) -> Result<(), DecodeError> {
        let claimed = match claimed {
            Claimed::None => None,
            Claimed::Tag(tag) => Some(tag),
            Claimed::All => return Ok(()),
        };
        if matches!(self, Unknown::Ignore) {
            return Ok(());
        }
        let mut known = Vec::from_iter(claimed);
        if !collect_fields(record, &mut known) {
            return Ok(());
        }
        let mut unknown = entries.keys().filter(|key| !known.contains(&key.as_str()));
        match self {
            Unknown::Ignore => {}
            Unknown::Reject => {
                if let Some(key) = unknown.next() {
                    return Err(DecodeError::unknown_field(key));
                }
            }
            Unknown::Collect(paths) => {
                let unknown = unknown.map(|key| Path::from_iter([PathSegment::Key(key.clone())]));
                paths.borrow_mut().extend(unknown);
            }
        }
        Ok(())
    }

    /// Returns a mark for the paths that a nested item collects.
    pub(crate) fn mark(self) -> usize {
        match self {
            Unknown::Collect(paths) => paths.borrow().len(),
            Unknown::Ignore | Unknown::Reject => 0,
        }
    }

    /// Discards the paths collected since `mark`.
    pub(crate) fn discard(self, mark: usize) {
        if let Unknown::Collect(paths) = self {
            paths.borrow_mut().truncate(mark);
        }
    }

    /// Decodes a nested item with `f` and attributes errors and unknown fields to
    /// `segment`.
    pub(crate) fn nested(
        self,
        segment: PathSegment,
        f: impl FnOnce() -> Result<(), DecodeError>,
    ) -> Result<(), DecodeError> {
        let mark = self.mark();
        if let Err(error) = f() {
            return Err(error.within(segment));
        }
        if let Unknown::Collect(paths) = self {
            for path in &mut paths.borrow_mut()[mark..] {
                path.prepend(segment.clone());
            }
        }
        Ok(())
    }
}

/// Collects the JSON names of the record's fields, including those of inline records.
///
/// Returns `false` if an inline field is not a record, which may consume any key.
fn collect_fields(record: &RecordShape, names: &mut Vec<&'static str>) -> bool {
    record.fields.iter().all(|field| {
        if !field.json.inline {
            names.push(field.json.name);
            names.extend_from_slice(field.json.aliases);
            return true;
        }
        let inner = (field.shape)().unwrapped().as_record();
        inner.is_some_and(|inner| collect_fields(inner, names))
    })
}
