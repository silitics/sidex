//! Conversion of documentation to Rustdoc.

/// Converts the documentation of a schema to Rustdoc.
///
/// Rustdoc compiles code blocks without a language as Rust code. Schemas are
/// independent of the target language, so this function marks these blocks, whether
/// they are fenced or indented, as `text`. The exception is indented code in list items
/// and block quotes, which stays unchanged.
pub fn rustdoc_text(docs: &str) -> String {
    let mut lines = Vec::new();
    let mut fence = None;
    let mut is_list = false;
    let mut is_after_blank = true;
    let mut indented_code = false;
    for line in docs.lines() {
        if let Some(open_fence) = fence {
            lines.push(line.to_owned());
            if closes_fence(line, open_fence) {
                fence = None;
            }
            continue;
        }
        let is_blank = line.trim().is_empty();
        // The content of list items is indented, too.
        let code = line.strip_prefix("    ").or(line.strip_prefix('\t'));
        let code = code.filter(|_| !is_blank && !is_list && (is_after_blank || indented_code));
        is_after_blank = is_blank;
        if let Some(code) = code {
            if !indented_code {
                indented_code = true;
                lines.push("```text".to_owned());
            }
            lines.push(code.to_owned());
            continue;
        }
        if indented_code && !is_blank {
            indented_code = false;
            close_indented_code(&mut lines);
        }
        if starts_list_item(line) {
            is_list = true;
        } else if !is_blank && !line.starts_with(char::is_whitespace) {
            is_list = false;
        }
        fence = opened_fence(line);
        if fence.is_some_and(|fence| trim_quote(line) == fence) {
            lines.push(format!("{}text", line.trim_end()));
        } else {
            lines.push(line.to_owned());
        }
    }
    if indented_code {
        close_indented_code(&mut lines);
    }
    if docs.ends_with('\n') {
        lines.push(String::new());
    }
    lines.join("\n")
}

/// Closes the code block at the end of `lines`, which blank lines may follow.
fn close_indented_code(lines: &mut Vec<String>) {
    let last = lines.iter().rposition(|line| !line.trim().is_empty());
    let end = last.expect("the code block should have an opening fence") + 1;
    lines.insert(end, "```".to_owned());
}

/// Returns the fence if `line` opens a fenced code block.
fn opened_fence(line: &str) -> Option<&str> {
    let line = trim_quote(line);
    ['`', '~'].into_iter().find_map(|c| {
        let fence = &line[..line.len() - line.trim_start_matches(c).len()];
        (fence.len() >= 3 && !line[fence.len()..].contains('`')).then_some(fence)
    })
}

/// Removes the markers of block quotes and whitespace around `line`.
fn trim_quote(line: &str) -> &str {
    line.trim_start_matches(|c: char| c == '>' || c.is_whitespace())
        .trim_end()
}

/// Whether `line` closes the code block that `fence` opened.
fn closes_fence(line: &str, fence: &str) -> bool {
    trim_quote(line)
        .strip_prefix(fence)
        .is_some_and(|rest| rest.chars().all(|c| fence.starts_with(c)))
}

/// Whether `line` starts with the marker of a list item.
fn starts_list_item(line: &str) -> bool {
    let line = line.trim_start();
    let marker = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let is_numbered = marker.len() < line.len();
    if is_numbered {
        marker.starts_with(". ") || marker.starts_with(") ")
    } else {
        ["- ", "* ", "+ "]
            .iter()
            .any(|bullet| marker.starts_with(bullet))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Code blocks without a language become text.
    #[test]
    fn code_blocks_are_text() {
        for (docs, expected) in [
            ("```\na\n```\nb", "```text\na\n```\nb"),
            ("> ```\n> a\n> ```\n> b", "> ```text\n> a\n> ```\n> b"),
            (
                "~~~~\n```\n~~~~~\n\n    a",
                "~~~~text\n```\n~~~~~\n\n```text\na\n```",
            ),
            (
                "Format:\n\n    a\n\n      b\n\nText.\n",
                "Format:\n\n```text\na\n\n  b\n```\n\nText.\n",
            ),
        ] {
            assert_eq!(rustdoc_text(docs), expected);
        }
    }

    /// Everything else does not change.
    #[test]
    fn other_text_is_unchanged() {
        for docs in [
            "",
            "A\n\nB\n",
            "```sidex\nrecord A {}\n```\n",
            "Text\n    continues.",
            "- Item\n\n    Paragraph of the item.\n\n1. Item\n\n    Paragraph.",
            "```rust\n\n    let a = 1;\n```",
        ] {
            assert_eq!(rustdoc_text(docs), docs);
        }
    }
}
