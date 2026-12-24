//! Lifecycle attributes of an item and their rendering in documentation.

use sidex_diagnostics::Result;
use sidex_ir as ir;

use crate::raw;

/// The lifecycle attributes of a definition, field, variant case, or schema.
#[derive(Clone, Debug, Default)]
pub struct Stability {
    /// The `#[deprecated]` attribute.
    pub deprecated: Option<Deprecated>,
    /// The `#[unstable]` attribute.
    pub unstable: Option<Unstable>,
    /// The `#[since]` attribute.
    pub since: Option<Since>,
}

impl Stability {
    /// Whether the item carries no lifecycle attribute.
    pub fn is_empty(&self) -> bool {
        self.deprecated.is_none() && self.unstable.is_none() && self.since.is_none()
    }
}

/// Arguments of a `#[deprecated]` attribute.
#[derive(Clone, Debug, Default)]
pub struct Deprecated {
    /// Version that deprecated the item.
    pub since: Option<String>,
    /// Migration guidance.
    pub note: Option<String>,
    /// Version that removes the item.
    pub remove_in: Option<String>,
}

/// Arguments of an `#[unstable]` attribute.
#[derive(Clone, Debug, Default)]
pub struct Unstable {
    /// Identifier of the unstable feature that the item belongs to.
    pub feature: Option<String>,
    /// Rationale.
    pub note: Option<String>,
    /// Link to a tracking issue.
    pub issue: Option<String>,
}

/// Arguments of a `#[since]` attribute.
#[derive(Clone, Debug)]
pub struct Since {
    /// Version that introduced the item.
    pub version: String,
}

/// Reads the lifecycle attributes from the typed attributes of any item.
pub fn stability_of(typed_attrs: &ir::TypedAttrs) -> Result<Stability> {
    // The attribute records of all targets have the same fields.
    let deprecated = ir::decode_typed_attrs::<raw::DefDeprecated>(typed_attrs, "deprecated")?;
    let unstable = ir::decode_typed_attrs::<raw::DefUnstable>(typed_attrs, "unstable")?;
    let since = ir::decode_typed_attrs::<raw::DefSince>(typed_attrs, "since")?;
    Ok(Stability {
        deprecated: deprecated.map(|attr| {
            Deprecated {
                since: attr.since,
                note: attr.note,
                remove_in: attr.remove_in,
            }
        }),
        unstable: unstable.map(|attr| {
            Unstable {
                feature: attr.feature,
                note: attr.note,
                issue: attr.issue,
            }
        }),
        since: since.map(|attr| {
            Since {
                version: attr.version,
            }
        }),
    })
}

/// Renders a Markdown paragraph describing `stability` for prepending to a doc
/// comment. Returns an empty string if there is nothing to describe.
pub fn render_doc_prelude(stability: &Stability) -> String {
    let lines = [
        stability.deprecated.as_ref().map(render_deprecated),
        stability.unstable.as_ref().map(render_unstable),
        stability
            .since
            .as_ref()
            .map(|since| format!("**Available since:** {}.", since.version)),
    ];
    let lines = lines.into_iter().flatten().collect::<Vec<_>>();
    if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n\n", lines.join("\n"))
    }
}

fn render_deprecated(deprecated: &Deprecated) -> String {
    let mut line = "**Deprecated".to_owned();
    if let Some(since) = &deprecated.since {
        line += &format!(" since {since}");
    }
    if let Some(remove_in) = &deprecated.remove_in {
        line += &format!("; will be removed in {remove_in}");
    }
    line += ".**";
    if let Some(note) = &deprecated.note {
        line += &format!(" {note}");
    }
    line
}

fn render_unstable(unstable: &Unstable) -> String {
    let mut line = "**Unstable".to_owned();
    if let Some(feature) = &unstable.feature {
        line += &format!(" (feature `{feature}`)");
    }
    line += ".**";
    if let Some(note) = &unstable.note {
        line += &format!(" {note}");
    }
    if let Some(issue) = &unstable.issue {
        line += &format!(" Tracking: {issue}");
    }
    line
}
