//! Formatter for Sidex schemas.
//!
//! [`format()`] prints the syntax tree of a schema in a canonical layout:
//!
//! - Imports are at the top, one per line and sorted. Imports from other bundles come
//!   before imports from the same bundle, with a blank line between bundles.
//! - Fields and cases are on their own lines, with a comma after each one.
//! - Lists of attribute arguments have one argument per line if they are too long.
//!
//! The formatter preserves all comments. A comment inside of something that is printed on
//! a single line moves to the line before it.

mod attrs;
mod defs;
mod imports;
mod printer;

use std::collections::HashSet;
use std::error;
use std::fmt;

use sidex_diagnostics::DiagnosticCtx;
use sidex_diagnostics::Report;
use sidex_ir as ir;
use sidex_syntax::Trivia;
use sidex_syntax::TriviaKind;
use sidex_syntax::ast;

use crate::imports::ImportLine;
use crate::printer::Printer;

/// Options of the formatter.
#[derive(Clone, Debug)]
pub struct FormatOptions {
    /// The line width from which on lists of attribute arguments are broken up.
    pub max_width: usize,
    /// The number of spaces per level of indentation.
    pub indent: usize,
    /// The imports to remove, given by their full paths, such as `::bundle::schema::*`.
    pub excluded_imports: HashSet<String>,
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            max_width: 80,
            indent: 4,
            excluded_imports: HashSet::new(),
        }
    }
}

/// Error for schemas with syntax errors.
#[derive(Debug)]
pub struct SyntaxError {
    report: Report,
}

impl SyntaxError {
    /// The diagnostics of the parser, whose spans refer to the source with index zero.
    pub fn report(&self) -> &Report {
        &self.report
    }
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the schema has syntax errors")
    }
}

impl error::Error for SyntaxError {}

/// Formats the schema `text`.
pub fn format(text: &str, options: &FormatOptions) -> Result<String, SyntaxError> {
    let ctx = DiagnosticCtx::new();
    let parsed = ctx.exec(|| sidex_syntax::parse(ir::SourceIdx::from(0), text));
    let report = ctx.report();
    if report.has_error() {
        return Err(SyntaxError { report });
    }

    let ast::Schema {
        docs, attrs, items, ..
    } = &parsed.schema;
    let (header, mut trivia) = parsed.trivia.split_at(header_len(&parsed));
    let mut imports = Vec::new();
    let mut defs = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        let next_start = items.get(idx + 1).map(|item| item.span().start);
        let (item_trivia, rest) = trivia.split_at(item_trivia_len(trivia, item, next_start));
        match item {
            ast::Item::Import(import) => {
                let lines = ImportLine::new(import, item_trivia, options);
                if lines.is_empty() {
                    // The next item keeps the comments of removed imports.
                    continue;
                }
                imports.extend(lines);
            }
            ast::Item::Def(def) => defs.push((def, item_trivia)),
        }
        trivia = rest;
    }

    let mut printer = Printer::new(options);
    printer.set_trivia(header);
    for line in &docs.lines {
        printer.trivia_before(line.span.start);
        printer.line(format_args!("//!{}", line.text));
    }
    if let Some(first) = attrs.first() {
        printer.trivia_before(first.span.start);
        printer.attrs("#!", attrs);
    }
    printer.trivia_before(usize::MAX);
    printer.separate();
    printer.imports(imports);
    printer.separate();
    printer.defs(&defs);
    printer.separate();
    printer.set_trivia(trivia);
    printer.trivia_before(usize::MAX);
    Ok(printer.finish())
}

/// The number of leading trivia that belong to the schema instead of its first item.
///
/// These are the trivia up to the documentation and the attributes of the schema, or the
/// last blank line.
fn header_len(parsed: &sidex_syntax::Parsed) -> usize {
    let docs_end = parsed.schema.docs.lines.last().map(|line| line.span.end);
    let attrs_end = parsed.schema.attrs.last().map(|attr| attr.span.end);
    let end = docs_end.max(attrs_end).unwrap_or(0);
    let first_start = match &parsed.schema.items[..] {
        [first, ..] => first.span().start,
        [] => usize::MAX,
    };
    let trivia = &parsed.trivia[..trivia_len(&parsed.trivia, first_start)];
    let blank_line = trivia
        .iter()
        .rposition(|trivia| trivia.kind == TriviaKind::BlankLine);
    let blank_line_len = blank_line.map_or(0, |idx| idx + 1);
    blank_line_len.max(trivia_len(trivia, end))
}

/// The number of `trivia` that belong to `item`.
///
/// These are the trivia before the end of the item and a comment on its last line.
fn item_trivia_len(trivia: &[Trivia], item: &ast::Item, next_start: Option<usize>) -> usize {
    let len = trivia_len(trivia, item.span().end);
    let has_trailing_comment = trivia.get(len).is_some_and(|trivia| {
        printer::is_trailing_comment(trivia)
            && next_start.is_none_or(|next_start| trivia.start < next_start)
    });
    len + usize::from(has_trailing_comment)
}

/// The number of `trivia` before `end`.
fn trivia_len(trivia: &[Trivia], end: usize) -> usize {
    trivia.partition_point(|trivia| trivia.start < end)
}
