//! Decoding of typed attributes and rendering of raw attributes.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use sidex::DecodeError;

use crate::Attr;
use crate::AttrKind;
use crate::AttrValue;
use crate::Value;

/// The typed attributes of an item, keyed by plugin name.
pub type TypedAttrs = BTreeMap<String, Value>;

/// Decodes the typed attributes that `plugin` contributes to an item.
///
/// Returns `None` if the item has no attributes of the plugin. Plugins in
/// *repeated* mode store a sequence with one entry per source attribute.
pub fn decode_typed_attrs<T: sidex::Decode>(
    typed_attrs: &TypedAttrs,
    plugin: &'static str,
) -> Result<Option<T>, TypedAttrsError> {
    typed_attrs
        .get(plugin)
        .map(sidex::formats::json::from_value)
        .transpose()
        .map_err(|error| TypedAttrsError { plugin, error })
}

/// The typed attributes of a plugin cannot be decoded.
///
/// This does not occur for an IR built by the same version of the compiler, which
/// builds the attributes according to the plugin's schema.
#[derive(Debug)]
pub struct TypedAttrsError {
    plugin: &'static str,
    error: DecodeError,
}

impl fmt::Display for TypedAttrsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid `{}` attributes: {}", self.plugin, self.error)
    }
}

impl Error for TypedAttrsError {}

impl fmt::Display for Attr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            AttrKind::Path(path) => f.write_str(path),
            AttrKind::List(list) => {
                write!(f, "{}(", list.path)?;
                for (idx, arg) in list.args.iter().enumerate() {
                    if idx != 0 {
                        f.write_str(", ")?;
                    }
                    arg.fmt(f)?;
                }
                f.write_str(")")
            }
            AttrKind::Assign(assign) => write!(f, "{} = {}", assign.path, assign.value),
            AttrKind::Value(value) => value.fmt(f),
        }
    }
}

impl fmt::Display for AttrValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AttrValue::Bool(value) => value.fmt(f),
            AttrValue::Number(number) => f.write_str(number),
            AttrValue::String(string) => write!(f, "{string:?}"),
            AttrValue::Path(path) => f.write_str(path),
            AttrValue::Tokens(tokens) => write!(f, "{{{}}}", tokens.text),
        }
    }
}
