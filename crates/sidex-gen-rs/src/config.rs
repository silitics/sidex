//! Configuration of the `rust` backend.

use std::collections::HashMap;

use serde::Deserialize;
use serde::Serialize;

/// Configuration of the `rust` backend in `sidex.toml`.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Traits to derive for every generated type.
    #[serde(default)]
    pub derive: Vec<String>,
    /// Names of the built-in plugins to activate.
    #[serde(default)]
    pub plugins: Vec<String>,
    /// Rust types replacing Sidex types.
    #[serde(default)]
    pub types: TypesConfig,
    /// Configuration of custom plugins, keyed by plugin name.
    #[serde(default)]
    pub plugin: HashMap<String, serde_json::Value>,
    /// Rust paths of the modules generated for other bundles, by bundle name.
    #[serde(default)]
    pub external: HashMap<String, String>,
    /// How opaque types are lowered into Rust types.
    #[serde(default)]
    pub opaque_lowering: OpaqueLowering,
    /// Groups for which to generate and implement marker traits.
    #[serde(default)]
    pub group_traits: Vec<String>,
    /// Trait names overriding the default `<Group>GroupMarker`, keyed by group.
    #[serde(default)]
    pub group_trait_names: HashMap<String, String>,
}

/// Strategy for lowering opaque definitions in the generated Rust code.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum OpaqueLowering {
    /// Use the type in the `#[rust(type = "...")]` attribute, which every
    /// opaque definition must have.
    #[default]
    Native,
    /// Ignore the attributes `#[rust(type = "...")]`, `#[rust(derive(...))]`,
    /// and `#[rust(attr(...))]`, and use the native type for the JSON types
    /// declared with `#[json(type = "...")]`. Opaque definitions without that
    /// attribute become JSON values.
    ///
    /// Drivers for conformance tests use this strategy to round-trip opaque
    /// values in their raw JSON shape.
    Json,
}

/// Rust types replacing Sidex types.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct TypesConfig {
    /// Rust type by fully qualified Sidex path, for instance,
    /// `::bundle::schema::Type`. Entries take precedence over the types that the
    /// generator uses for `::core::builtins`.
    #[serde(default)]
    pub table: HashMap<String, String>,
}
