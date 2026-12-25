//! Configuration of the generator in the bundle manifest.

use std::collections::BTreeMap;
use std::collections::HashMap;

use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;

/// Configuration of the TypeScript generator.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Names of additional plugins to activate.
    #[serde(default)]
    pub plugins: Vec<String>,
    /// Mapping of definitions to TypeScript types.
    #[serde(default)]
    pub types: TypesConfig,
    /// Configuration of custom plugins, keyed by plugin name.
    #[serde(default)]
    pub plugin: HashMap<String, serde_json::Value>,
    /// Modules containing the generated code of other bundles, keyed by bundle
    /// name.
    #[serde(default)]
    pub external: BTreeMap<String, String>,
    /// How opaque types are lowered into TypeScript types.
    #[serde(default)]
    pub opaque_lowering: OpaqueLowering,
}

/// Strategy for lowering opaque definitions in the generated TypeScript code.
///
/// Both strategies have the same effect, because an opaque type has no attribute
/// for a TypeScript type. The option exists for consistency with other backends.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum OpaqueLowering {
    /// Use the type in the `#[json(type = "...")]` attribute, or `unknown` if
    /// there is none.
    #[default]
    Native,
    /// Same as [`Self::Native`].
    Json,
}

/// Mapping of definitions to TypeScript types.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct TypesConfig {
    /// TypeScript types keyed by path, for example `::core::builtins::string`.
    ///
    /// The entries of the manifest extend the default table, which maps the
    /// built-in types.
    #[serde(default = "default_table", deserialize_with = "extend_default_table")]
    pub table: HashMap<String, String>,
}

/// Default TypeScript type for `::core::builtins::Sequence`.
pub(crate) const SEQUENCE: &str = "__sidex_types.builtins.Sequence";

/// Default TypeScript type for `::core::builtins::Map`.
pub(crate) const MAP: &str = "__sidex_types.builtins.ObjectMap";

/// Default TypeScript type for `::core::builtins::string`.
pub(crate) const STRING: &str = "__sidex_types.builtins.String";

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
        ("::core::builtins::string", STRING),
        ("::core::builtins::bytes", "__sidex_types.builtins.Bytes"),
        ("::core::builtins::i8", "__sidex_types.builtins.I8"),
        ("::core::builtins::i16", "__sidex_types.builtins.I16"),
        ("::core::builtins::i32", "__sidex_types.builtins.I32"),
        ("::core::builtins::i64", "__sidex_types.builtins.I64"),
        ("::core::builtins::u8", "__sidex_types.builtins.U8"),
        ("::core::builtins::u16", "__sidex_types.builtins.U16"),
        ("::core::builtins::u32", "__sidex_types.builtins.U32"),
        ("::core::builtins::u64", "__sidex_types.builtins.U64"),
        ("::core::builtins::idx", "__sidex_types.builtins.Idx"),
        ("::core::builtins::f32", "__sidex_types.builtins.F32"),
        ("::core::builtins::f64", "__sidex_types.builtins.F64"),
        ("::core::builtins::bool", "__sidex_types.builtins.Bool"),
        ("::core::builtins::uuid", "__sidex_types.builtins.Uuid"),
        (
            "::core::builtins::timestamp",
            "__sidex_types.builtins.Timestamp",
        ),
        ("::core::builtins::date", "__sidex_types.builtins.Date"),
        ("::core::builtins::json", "__sidex_types.builtins.Json"),
        ("::core::builtins::Sequence", SEQUENCE),
        ("::core::builtins::Map", MAP),
    ]
    .into_iter()
    .map(|(path, typ)| (path.to_owned(), typ.to_owned()))
    .collect()
}
