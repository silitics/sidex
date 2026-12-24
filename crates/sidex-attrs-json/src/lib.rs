#![doc = include_str!("../README.md")]
//!
//! The attributes are defined in
//! [`lib/json/schemas/attrs.sidex`](https://github.com/silitics/sidex/blob/main/crates/sidex-core/lib/json/schemas/attrs.sidex).
//! This crate parses their string arguments and fills in defaults. Code
//! generators read them with the function for the respective item, for example
//! [`field_attrs`], and derive JSON names from the result, for example with
//! [`JsonRecordTypeAttrs::field_name`].
//!
//! The compiler calls [`check`] to reject schemas without a well-defined JSON
//! representation.

mod check;
mod generated;
pub mod types;

use sidex_diagnostics::Diagnostic;
use sidex_diagnostics::Result;
use sidex_ir as ir;
use sidex_ir::rename::RenameFunction;

pub use crate::check::check;
pub use crate::check::json_keys;
pub use crate::generated::attrs as raw;
use crate::types::JsonUnionType;

/// Name of the plugin in the typed attributes of the IR.
const PLUGIN: &str = "json";

/// JSON attributes of an opaque type.
#[derive(Debug, Clone, Default)]
pub struct JsonOpaqueTypeAttrs {
    /// JSON types of the values, e.g. `string|null`.
    pub typ: Option<JsonUnionType>,
    /// JSON Schema path emitted as `$ref` for the opaque type.
    pub schema: Option<String>,
}

/// JSON attributes of a record type.
#[derive(Debug, Clone)]
pub struct JsonRecordTypeAttrs {
    /// Default rename function applied to each field name.
    pub rename_all: RenameFunction,
}

/// JSON attributes of a record field.
#[derive(Debug, Clone, Default)]
pub struct JsonFieldAttrs {
    /// Explicit JSON name.
    pub name: Option<String>,
    /// Rename function applied to the field name.
    pub rename: Option<RenameFunction>,
    /// Whether to inline the field's contents into the enclosing object.
    pub inline: bool,
    /// Additional JSON names accepted when reading.
    pub aliases: Vec<String>,
}

/// JSON attributes of a variant type.
#[derive(Debug, Clone)]
pub struct JsonVariantTypeAttrs {
    /// Default rename function applied to each case name.
    pub rename_all: RenameFunction,
    /// The tagging strategy.
    pub tagged: JsonTaggedAttr,
    /// JSON name of the field holding the tag.
    pub tag: String,
    /// Default JSON name of the field holding the payload.
    pub content: String,
}

/// JSON attributes of a variant case.
#[derive(Debug, Clone, Default)]
pub struct JsonVariantAttrs {
    /// Explicit JSON name.
    pub name: Option<String>,
    /// Rename function applied to the case name.
    pub rename: Option<RenameFunction>,
    /// JSON name of the field holding the payload of this case.
    pub content: Option<String>,
    /// Whether the case holds values that select no other case. Its payload is
    /// the entire value, which is also written as is, without a tag.
    pub fallback: bool,
}

/// How the JSON representation of a variant identifies the case.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum JsonTaggedAttr {
    /// An object with a tag field and a content field.
    Adjacently,
    /// An object whose only key is the tag.
    Externally,
    /// The object of a record payload with an additional tag field.
    #[default]
    Internally,
    /// The payload alone.
    Implicitly,
}

/// Reads the JSON attributes of the opaque type `def`.
pub fn opaque_type_attrs(def: &ir::Def) -> Result<JsonOpaqueTypeAttrs> {
    let Some(raw) = decode::<raw::OpaqueTypeAttrs>(&def.typed_attrs)? else {
        return Ok(JsonOpaqueTypeAttrs::default());
    };
    Ok(JsonOpaqueTypeAttrs {
        typ: raw.typ.map(|typ| typ.parse()).transpose()?,
        schema: raw.schema,
    })
}

/// Reads the JSON attributes of the record type `def`.
pub fn record_type_attrs(def: &ir::Def) -> Result<JsonRecordTypeAttrs> {
    let defaults = JsonRecordTypeAttrs::default();
    let Some(raw) = decode::<raw::RecordTypeAttrs>(&def.typed_attrs)? else {
        return Ok(defaults);
    };
    Ok(JsonRecordTypeAttrs {
        rename_all: parse_rename(raw.rename_all)?.unwrap_or(defaults.rename_all),
    })
}

/// Reads the JSON attributes of `field`.
pub fn field_attrs(field: &ir::Field) -> Result<JsonFieldAttrs> {
    let Some(raw) = decode::<raw::FieldAttrs>(&field.typed_attrs)? else {
        return Ok(JsonFieldAttrs::default());
    };
    Ok(JsonFieldAttrs {
        name: raw.name,
        rename: parse_rename(raw.rename)?,
        inline: raw.inline.unwrap_or(false),
        aliases: raw.alias.unwrap_or_default(),
    })
}

/// Reads the JSON attributes of the variant type `def`.
pub fn variant_type_attrs(def: &ir::Def) -> Result<JsonVariantTypeAttrs> {
    let defaults = JsonVariantTypeAttrs::default();
    let Some(raw) = decode::<raw::VariantTypeAttrs>(&def.typed_attrs)? else {
        return Ok(defaults);
    };
    Ok(JsonVariantTypeAttrs {
        rename_all: parse_rename(raw.rename_all)?.unwrap_or(defaults.rename_all),
        tagged: parse_tagged(raw.tagged)?.unwrap_or(defaults.tagged),
        tag: raw.tag.unwrap_or(defaults.tag),
        content: raw.content.unwrap_or(defaults.content),
    })
}

/// Reads the JSON attributes of the variant case `variant`.
pub fn variant_attrs(variant: &ir::Variant) -> Result<JsonVariantAttrs> {
    let Some(raw) = decode::<raw::VariantAttrs>(&variant.typed_attrs)? else {
        return Ok(JsonVariantAttrs::default());
    };
    Ok(JsonVariantAttrs {
        name: raw.name,
        rename: parse_rename(raw.rename)?,
        content: raw.content,
        fallback: raw.fallback.unwrap_or(false),
    })
}

impl Default for JsonRecordTypeAttrs {
    fn default() -> Self {
        Self {
            rename_all: RenameFunction::CamelCase,
        }
    }
}

impl JsonRecordTypeAttrs {
    /// The JSON name of `field`.
    ///
    /// An explicit name takes precedence over the rename function of the field,
    /// which takes precedence over the one of the record.
    pub fn field_name(&self, field: &ir::Field, attrs: &JsonFieldAttrs) -> String {
        json_name(
            field.name.as_str(),
            attrs.name.as_ref(),
            attrs.rename.as_ref().unwrap_or(&self.rename_all),
        )
    }
}

impl Default for JsonVariantTypeAttrs {
    fn default() -> Self {
        Self {
            rename_all: RenameFunction::PascalCase,
            tagged: JsonTaggedAttr::default(),
            tag: "tag".to_owned(),
            content: "content".to_owned(),
        }
    }
}

impl JsonVariantTypeAttrs {
    /// The JSON name of the case `variant`.
    ///
    /// An explicit name takes precedence over the rename function of the case,
    /// which takes precedence over the one of the variant type.
    pub fn variant_name(&self, variant: &ir::Variant, attrs: &JsonVariantAttrs) -> String {
        json_name(
            variant.name.as_str(),
            attrs.name.as_ref(),
            attrs.rename.as_ref().unwrap_or(&self.rename_all),
        )
    }

    /// Whether the object of the case with the given attributes and the payload
    /// `typ` contains the fields of the payload next to the tag.
    ///
    /// This is the case for the records of an internally tagged variant unless the
    /// case has an explicit content name. Wrappers hide what they wrap, so the
    /// payload is in the content field if it is a wrapper of a record.
    pub fn is_payload_merged(&self, ir: &ir::Ir, attrs: &JsonVariantAttrs, typ: &ir::Type) -> bool {
        self.may_merge_payload(attrs) && ir.record_type(typ).is_some()
    }

    /// Whether the payload of the case with the given attributes is next to the tag if it
    /// is a record.
    pub fn may_merge_payload(&self, attrs: &JsonVariantAttrs) -> bool {
        self.tagged == JsonTaggedAttr::Internally && attrs.content.is_none()
    }

    /// The JSON name of the field holding the payload of a case.
    pub fn content_name<'a>(&'a self, attrs: &'a JsonVariantAttrs) -> &'a str {
        attrs.content.as_deref().unwrap_or(&self.content)
    }
}

/// Decodes the JSON attributes of an item into their generated type.
fn decode<T: sidex::Decode>(typed_attrs: &ir::TypedAttrs) -> Result<Option<T>> {
    Ok(ir::decode_typed_attrs(typed_attrs, PLUGIN)?)
}

/// The JSON name of an item called `name` in the schema.
fn json_name(name: &str, explicit: Option<&String>, rename: &RenameFunction) -> String {
    explicit.cloned().unwrap_or_else(|| rename.apply_to(name))
}

fn parse_rename(rename: Option<String>) -> Result<Option<RenameFunction>> {
    Ok(rename.map(|rename| rename.parse()).transpose()?)
}

fn parse_tagged(tagged: Option<String>) -> Result<Option<JsonTaggedAttr>> {
    match tagged.as_deref() {
        None => Ok(None),
        Some("adjacently") => Ok(Some(JsonTaggedAttr::Adjacently)),
        Some("externally") => Ok(Some(JsonTaggedAttr::Externally)),
        Some("internally") => Ok(Some(JsonTaggedAttr::Internally)),
        Some("implicitly") => Ok(Some(JsonTaggedAttr::Implicitly)),
        Some(tagged) => {
            Err(Box::new(Diagnostic::error(format!(
                "Unknown `tagged` value `{tagged}`, expected one of: \
                 adjacently, externally, internally, implicitly."
            ))))
        }
    }
}
