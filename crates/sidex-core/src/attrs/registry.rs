//! Discovery of the attribute schemas of plugins.
//!
//! The attribute `#[attrs(…)]` marks a record as an attribute schema. The record `Attrs`
//! in `lib/core/schemas/attrs.sidex` documents its arguments. They are interpreted here
//! because there are no schemas to parse them with yet.

use std::collections::HashMap;

use sidex_diagnostics::Diagnostic;
use sidex_ir as ir;

/// A position of attributes.
///
/// Corresponds to the variant `AttrTarget` in `lib/core/schemas/attrs.sidex`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum AttrTarget {
    Schema,
    /// A definition of any kind.
    Def,
    Alias,
    Opaque,
    Record,
    Variant,
    Wrapper,
    Field,
    VariantCase,
}

impl AttrTarget {
    /// The items at the position, for messages.
    pub(crate) fn plural(self) -> &'static str {
        match self {
            Self::Schema => "schemas",
            Self::Def => "definitions",
            Self::Alias => "aliases",
            Self::Opaque => "opaque types",
            Self::Record => "records",
            Self::Variant => "variants",
            Self::Wrapper => "wrappers",
            Self::Field => "fields",
            Self::VariantCase => "cases",
        }
    }

    fn from_path(path: &str) -> Option<Self> {
        Some(match path {
            "Schema" | "schema" => Self::Schema,
            "Def" | "def" => Self::Def,
            "Alias" | "alias" => Self::Alias,
            "Opaque" | "opaque" => Self::Opaque,
            "Record" | "record" => Self::Record,
            "Variant" | "variant" => Self::Variant,
            "Wrapper" | "wrapper" => Self::Wrapper,
            "Field" | "field" => Self::Field,
            "VariantCase" | "variant_case" => Self::VariantCase,
            _ => return None,
        })
    }
}

/// The schema of the attributes that a plugin supports for a target.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AttrSchema<'ir> {
    pub(crate) def: &'ir ir::Def,
    /// Whether each attribute is a separate value instead of all being merged into one.
    pub(crate) is_repeated: bool,
}

/// The attribute schemas of all plugins.
#[derive(Debug)]
pub(crate) struct PluginRegistry<'ir> {
    schemas: HashMap<(&'ir str, AttrTarget), AttrSchema<'ir>>,
}

impl<'ir> PluginRegistry<'ir> {
    /// Collects the attribute schemas in `ir` and reports the ones with an invalid
    /// attribute `#[attrs(…)]`.
    ///
    /// Later schemas have precedence, so bundles can replace the schemas of plugins that
    /// are part of the compiler.
    pub(crate) fn new(ir: &'ir ir::Ir) -> Self {
        let mut schemas = HashMap::new();
        for def in &ir.defs {
            for attr in &def.attrs {
                if let ir::AttrKind::List(list) = &attr.kind
                    && list.path == "attrs"
                {
                    match parse_attrs_args(&list.args) {
                        Ok((plugin, target, is_repeated)) => {
                            schemas.insert((plugin, target), AttrSchema { def, is_repeated });
                        }
                        Err(message) => {
                            Diagnostic::error(message)
                                .with_labeled_span(
                                    attr.span.clone().or_else(|| def.span.clone()),
                                    "invalid attribute schema",
                                )
                                .emit();
                        }
                    }
                }
            }
        }
        Self { schemas }
    }

    pub(crate) fn get(&self, plugin: &'ir str, target: AttrTarget) -> Option<AttrSchema<'ir>> {
        // Schemas for a kind of definition have precedence over schemas for any definition.
        let targets = match target {
            AttrTarget::Schema | AttrTarget::Field | AttrTarget::VariantCase => {
                [Some(target), None]
            }
            _ => [Some(target), Some(AttrTarget::Def)],
        };
        let mut targets = targets.into_iter().flatten();
        targets.find_map(|target| self.schemas.get(&(plugin, target)).copied())
    }

    /// Whether the plugin has attributes for any target.
    pub(crate) fn contains(&self, plugin: &str) -> bool {
        self.schemas.keys().any(|(other, _)| *other == plugin)
    }
}

/// Parses the arguments of `#[attrs(…)]` into the plugin, the target, and whether the
/// attributes are repeated.
///
/// An error is the message of a diagnostic.
fn parse_attrs_args(args: &[ir::Attr]) -> Result<(&str, AttrTarget, bool), String> {
    let mut plugin = None;
    let mut target = None;
    let mut is_repeated = false;
    for arg in args {
        match &arg.kind {
            ir::AttrKind::Path(path) if path == "repeated" => is_repeated = true,
            ir::AttrKind::Assign(assign) => {
                match (assign.path.as_str(), &assign.value) {
                    ("plugin", ir::AttrValue::String(value)) => plugin = Some(value.as_str()),
                    ("target", ir::AttrValue::Path(path)) => {
                        let known = AttrTarget::from_path(path);
                        target = Some(known.ok_or_else(|| {
                            format!("Unknown target `{path}` of an attribute schema.")
                        })?);
                    }
                    ("repeated", ir::AttrValue::Bool(value)) => is_repeated = *value,
                    _ => return Err(format!("`#[attrs(…)]` does not support `{arg}`.")),
                }
            }
            _ => return Err(format!("`#[attrs(…)]` does not support `{arg}`.")),
        }
    }
    let plugin = plugin.ok_or("`#[attrs(…)]` requires the argument `plugin = \"…\"`.")?;
    let target = target.ok_or("`#[attrs(…)]` requires the argument `target = …`.")?;
    Ok((plugin, target, is_repeated))
}
