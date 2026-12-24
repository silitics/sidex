//! Formatting of imports.

use sidex_syntax::Trivia;
use sidex_syntax::ast;

use crate::FormatOptions;
use crate::printer::Printer;

/// An import of a single path.
pub(crate) struct ImportLine<'a> {
    /// The bundle if it is another one.
    external_bundle: Option<&'a str>,
    path: String,
    /// The end of the import in the source.
    end: usize,
    trivia: &'a [Trivia],
}

impl<'a> ImportLine<'a> {
    /// Splits `import` into lines, where the first one gets the trivia.
    pub(crate) fn new(
        import: &'a ast::Import,
        trivia: &'a [Trivia],
        options: &FormatOptions,
    ) -> Vec<Self> {
        let lines = import.paths().into_iter().filter_map(|path| {
            let rendered = path.to_string();
            if options.excluded_imports.contains(&rendered) {
                return None;
            }
            let bundle = path.segments.first().map(|segment| segment.as_str());
            Some(Self {
                external_bundle: bundle.filter(|&bundle| {
                    path.is_absolute || options.external_bundles.contains(bundle)
                }),
                path: rendered,
                end: import.span.end,
                trivia: &[],
            })
        });
        let mut lines = lines.collect::<Vec<_>>();
        if let Some(first) = lines.first_mut() {
            first.trivia = trivia;
        }
        lines
    }
}

impl<'a> Printer<'a> {
    /// Prints the imports sorted and grouped by bundle.
    pub(crate) fn imports(&mut self, mut lines: Vec<ImportLine<'a>>) {
        lines.sort_by(|a, b| {
            let is_internal = |line: &ImportLine<'_>| line.external_bundle.is_none();
            let by_origin = is_internal(a).cmp(&is_internal(b));
            by_origin.then_with(|| a.path.cmp(&b.path))
        });
        for group in lines.chunk_by(|a, b| a.external_bundle == b.external_bundle) {
            self.separate();
            for line in group {
                self.set_trivia(line.trivia);
                self.comments_before(line.end);
                self.line(format_args!("import {}", line.path));
                self.trailing_comment(usize::MAX);
            }
        }
    }
}
