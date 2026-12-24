//! Rendering of diagnostics and reports with [Ariadne][ariadne].

use std::collections::HashMap;
use std::fmt;
use std::io;

use sidex_ir as ir;

use crate::Diagnostic;
use crate::Severity;

/// Source identifier for identifying an Ariadne source in [`Cache`].
type SourceId = Option<ir::SourceIdx>;

/// A source cache for Ariadne backed by a slice of [`ir::Source`].
pub struct Cache<'s> {
    sources: &'s [ir::Source],
    cache: HashMap<SourceId, ariadne::Source>,
}

impl<'s> Cache<'s> {
    pub fn new(sources: &'s [ir::Source]) -> Self {
        Self {
            sources,
            cache: HashMap::new(),
        }
    }
}

impl ariadne::Cache<SourceId> for Cache<'_> {
    fn fetch(&mut self, id: &SourceId) -> Result<&ariadne::Source, Box<dyn fmt::Debug + '_>> {
        Ok(self.cache.entry(*id).or_insert_with(|| {
            let text = id.and_then(|idx| self.sources[idx.idx()].text.as_deref());
            ariadne::Source::from(text.unwrap_or_default())
        }))
    }

    fn display<'a>(&self, id: &'a SourceId) -> Option<Box<dyn fmt::Display + 'a>> {
        let origin = self.sources[id.as_ref()?.idx()].origin.clone()?;
        Some(Box::new(origin))
    }
}

/// A source span implementing [`ariadne::Span`].
struct Span {
    /// The source id of the span.
    src: SourceId,
    /// The first character of the span.
    start: usize,
    /// The position after the last character of the span.
    end: usize,
}

impl From<ir::Span> for Span {
    fn from(span: ir::Span) -> Self {
        Self {
            src: Some(span.src),
            start: span.start,
            end: span.end,
        }
    }
}

impl ariadne::Span for Span {
    type SourceId = SourceId;

    fn source(&self) -> &Self::SourceId {
        &self.src
    }

    fn start(&self) -> usize {
        self.start
    }

    fn end(&self) -> usize {
        self.end
    }
}

/// Converts a diagnostic severity to [`ariadne::ReportKind`].
///
/// We cannot implement a conversion trait because [`ariadne`] is a private dependency.
fn to_report_kind(severity: Severity) -> ariadne::ReportKind {
    match severity {
        Severity::Error => ariadne::ReportKind::Error,
        Severity::Warning => ariadne::ReportKind::Warning,
        Severity::Hint => ariadne::ReportKind::Advice,
    }
}

/// Renders a diagnostic to the given *writer* using the given *cache*.
///
/// Debug builds of Sidex also render where the compiler created the diagnostic.
pub fn render<W: io::Write>(
    cache: &mut Cache<'_>,
    diagnostic: &Diagnostic,
    has_color: bool,
    mut writer: W,
) -> io::Result<()> {
    let src_id = diagnostic.span.as_ref().map(|span| span.src);
    let offset = diagnostic
        .span
        .as_ref()
        .map(|span| span.start)
        .unwrap_or_default();
    let mut builder =
        ariadne::Report::<Span>::build(to_report_kind(diagnostic.severity), src_id, offset)
            .with_config(ariadne::Config::default().with_color(has_color));
    builder.set_message(diagnostic.message());
    builder.add_labels(diagnostic.labels.iter().map(|label| {
        ariadne::Label::new(label.span().clone().into()).with_message(&label.message)
    }));
    if diagnostic.labels.is_empty()
        && let Some(span) = &diagnostic.span
    {
        // Without any label, the location would not be shown.
        builder.add_label(ariadne::Label::new(span.clone().into()));
    }
    if let Some(help) = &diagnostic.help {
        builder.set_help(help);
    }
    builder.finish().write(cache, &mut writer)?;

    if cfg!(debug_assertions) {
        write!(
            writer,
            "\nCreated At:\n   {}:{}:{}\n",
            diagnostic.created_at.file(),
            diagnostic.created_at.line(),
            diagnostic.created_at.column()
        )?;
    }

    writeln!(writer)
}
