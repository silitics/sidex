//! Lifecycle attributes of an item and their rendering in documentation.

use sidex_diagnostics::Result;
use sidex_ir as ir;

use crate::Deprecated;
use crate::Since;
use crate::Unstable;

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

/// Reads the lifecycle attributes from the typed attributes of any item.
pub fn stability_of(typed_attrs: &ir::TypedAttrs) -> Result<Stability> {
    // The attribute records of all targets have the same fields.
    Ok(Stability {
        deprecated: ir::decode_typed_attrs(typed_attrs, "deprecated")?,
        unstable: ir::decode_typed_attrs(typed_attrs, "unstable")?,
        since: ir::decode_typed_attrs(typed_attrs, "since")?,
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
