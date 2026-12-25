//! Configuration of the generator in the bundle manifest.

use std::collections::HashMap;

use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;

/// Configuration of the Python generator.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Mapping of definitions to Python types.
    #[serde(default)]
    pub types: TypesConfig,
    /// Python modules containing the generated code of other bundles, keyed by
    /// bundle name. The default is a module named like the bundle.
    #[serde(default)]
    pub external: HashMap<String, String>,
    /// How opaque types are lowered into Python types.
    #[serde(default)]
    pub opaque_lowering: OpaqueLowering,
}

/// Strategy for lowering opaque definitions in the generated Python code.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum OpaqueLowering {
    /// Use the type in the `#[py(typ = "...")]` attribute if there is one, and
    /// the JSON types in the `#[json(type = "...")]` attribute otherwise.
    #[default]
    Native,
    /// Always use the JSON types in the `#[json(type = "...")]` attribute, or
    /// any JSON value if there is none.
    ///
    /// Drivers for conformance tests use this strategy to round-trip opaque
    /// values in their raw JSON shape.
    Json,
}

/// Mapping of definitions to Python types.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct TypesConfig {
    /// Python types keyed by path, for example `::core::builtins::string`.
    ///
    /// The entries of the manifest extend the default table, which maps the
    /// built-in types.
    #[serde(default = "default_table", deserialize_with = "extend_default_table")]
    pub table: HashMap<String, String>,
}

impl Default for TypesConfig {
    fn default() -> Self {
        Self {
            table: default_table(),
        }
    }
}

fn extend_default_table<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<HashMap<String, String>, D::Error> {
    let mut table = default_table();
    table.extend(HashMap::<String, String>::deserialize(deserializer)?);
    Ok(table)
}

fn default_table() -> HashMap<String, String> {
    [
        ("::core::builtins::string", "str"),
        ("::core::builtins::bytes", "_sidex.Bytes"),
        ("::core::builtins::i8", "_sidex.I8"),
        ("::core::builtins::i16", "_sidex.I16"),
        ("::core::builtins::i32", "_sidex.I32"),
        ("::core::builtins::i64", "_sidex.I64"),
        ("::core::builtins::u8", "_sidex.U8"),
        ("::core::builtins::u16", "_sidex.U16"),
        ("::core::builtins::u32", "_sidex.U32"),
        ("::core::builtins::u64", "_sidex.U64"),
        ("::core::builtins::idx", "_sidex.Idx"),
        ("::core::builtins::f32", "_sidex.F32"),
        ("::core::builtins::f64", "_sidex.F64"),
        ("::core::builtins::bool", "_sidex.Bool"),
        ("::core::builtins::uuid", "_sidex.Uuid"),
        ("::core::builtins::timestamp", "_sidex.Timestamp"),
        ("::core::builtins::date", "_sidex.Date"),
        ("::core::builtins::json", "_sidex.Json"),
        ("::core::builtins::Sequence", "list"),
        ("::core::builtins::Map", "dict"),
    ]
    .into_iter()
    .map(|(path, typ)| (path.to_owned(), typ.to_owned()))
    .collect()
}
