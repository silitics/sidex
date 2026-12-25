//! Rendering of documentation as JSDoc comments.

use sidex_attrs_api::Deprecated;
use sidex_attrs_api::Stability;
use sidex_attrs_api::Unstable;

/// Renders a comment with the Markdown text `docs` and a tag for each lifecycle
/// attribute.
///
/// Returns an empty string if there is nothing to document. The comment ends with
/// a line break because `tsserver` attaches it to the declaration on the next
/// line.
pub fn render(docs: &str, stability: &Stability) -> String {
    let tags = [
        stability.deprecated.as_ref().map(deprecated_tag),
        stability.unstable.as_ref().map(experimental_tag),
        stability
            .since
            .as_ref()
            .map(|since| format!("@since {}", since.version)),
    ];
    let tags = tags.into_iter().flatten().collect::<Vec<_>>();
    let docs = docs.trim_end();
    let mut lines = docs.lines().collect::<Vec<_>>();
    if lines.is_empty() && tags.is_empty() {
        return String::new();
    }
    let mut comment = "/**\n".to_owned();
    let has_docs = !lines.is_empty();
    lines.extend(tags.iter().map(String::as_str));
    for (idx, line) in lines.iter().enumerate() {
        if has_docs && idx == lines.len() - tags.len() {
            comment += " *\n";
        }
        comment += &format!(" * {}\n", line.replace("*/", "*\\/"));
    }
    comment + " */\n"
}

fn deprecated_tag(deprecated: &Deprecated) -> String {
    let mut versions = Vec::new();
    if let Some(since) = &deprecated.since {
        versions.push(format!("since {since}"));
    }
    if let Some(remove_in) = &deprecated.remove_in {
        versions.push(format!("will be removed in {remove_in}"));
    }
    let mut tag = "@deprecated".to_owned();
    if !versions.is_empty() {
        let separator = if deprecated.since.is_some() {
            " "
        } else {
            " — "
        };
        tag += &format!("{separator}{}", versions.join("; "));
    }
    if let Some(note) = &deprecated.note {
        let separator = if versions.is_empty() { " — " } else { ". " };
        tag += &format!("{separator}{note}");
    }
    tag
}

fn experimental_tag(unstable: &Unstable) -> String {
    let mut tag = "@experimental".to_owned();
    if let Some(feature) = &unstable.feature {
        tag += &format!(" (feature `{feature}`)");
    }
    if let Some(note) = &unstable.note {
        tag += &format!(" — {note}");
    }
    if let Some(issue) = &unstable.issue {
        tag += &format!(" Tracking: {issue}");
    }
    tag
}
