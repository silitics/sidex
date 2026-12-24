//! Output of lines with the comments and blank lines of the source.

use std::fmt;

use sidex_syntax::Trivia;
use sidex_syntax::TriviaKind;

use crate::FormatOptions;

/// Prints lines and places trivia between them.
///
/// The printer has a cursor into the trivia of the source. Printing an element of the
/// syntax tree starts with printing the trivia before it.
pub(crate) struct Printer<'a> {
    pub(crate) options: &'a FormatOptions,
    /// The trivia that are not printed yet.
    trivia: &'a [Trivia],
    output: String,
    /// The number of spaces before lines.
    indent: usize,
    /// Whether no line has been printed since the start of the output or block.
    is_block_start: bool,
    /// Whether there is a blank line before the next line.
    is_separated: bool,
}

impl<'a> Printer<'a> {
    pub(crate) fn new(options: &'a FormatOptions) -> Self {
        Self {
            options,
            trivia: &[],
            output: String::new(),
            indent: 0,
            is_block_start: true,
            is_separated: false,
        }
    }

    pub(crate) fn finish(self) -> String {
        self.output
    }

    /// The number of spaces before lines.
    pub(crate) fn indent(&self) -> usize {
        self.indent
    }

    /// Replaces the trivia of the following elements.
    pub(crate) fn set_trivia(&mut self, trivia: &'a [Trivia]) {
        self.trivia = trivia;
    }

    /// Prints `text` on its own line.
    pub(crate) fn line(&mut self, text: impl fmt::Display) {
        if self.is_separated {
            self.output.push('\n');
        }
        self.is_separated = false;
        self.is_block_start = false;
        let line = format!("{:indent$}{text}", "", indent = self.indent);
        self.output.push_str(line.trim_end());
        self.output.push('\n');
    }

    /// Adds a blank line before the next line unless it is the first one of a block.
    pub(crate) fn separate(&mut self) {
        self.is_separated = !self.is_block_start;
    }

    /// Indents the following lines.
    pub(crate) fn start_block(&mut self) {
        self.indent += self.options.indent;
        self.is_block_start = true;
    }

    /// Ends the block that was started last.
    pub(crate) fn end_block(&mut self) {
        self.indent -= self.options.indent;
        self.is_separated = false;
    }

    /// Whether there is a comment before `end` that is not printed yet.
    pub(crate) fn has_comment_before(&self, end: usize) -> bool {
        let mut trivia = self.trivia.iter().take_while(|trivia| trivia.start < end);
        trivia.any(|trivia| trivia.kind != TriviaKind::BlankLine)
    }

    /// Prints the comments and blank lines before `end`.
    pub(crate) fn trivia_before(&mut self, end: usize) {
        while let Some(kind) = self.next_trivia(end) {
            match kind {
                TriviaKind::BlankLine => self.separate(),
                comment => self.line(comment),
            }
        }
    }

    /// Prints the comments before `end` without the blank lines.
    pub(crate) fn comments_before(&mut self, end: usize) {
        while let Some(kind) = self.next_trivia(end) {
            if *kind != TriviaKind::BlankLine {
                self.line(kind);
            }
        }
    }

    /// Advances the cursor if the next trivia is before `end`.
    fn next_trivia(&mut self, end: usize) -> Option<&'a TriviaKind> {
        let (trivia, rest) = self.trivia.split_first()?;
        if trivia.start >= end {
            return None;
        }
        self.trivia = rest;
        Some(&trivia.kind)
    }

    /// Prints the next comment at the end of the last line if that is where it is in the
    /// source and if it starts before `end`.
    pub(crate) fn trailing_comment(&mut self, end: usize) {
        if let Some((trivia, rest)) = self.trivia.split_first()
            && trivia.start < end
            && is_trailing_comment(trivia)
        {
            self.trivia = rest;
            self.output.truncate(self.output.trim_end().len());
            let comment = trivia.kind.to_string();
            self.output.push(' ');
            self.output.push_str(comment.trim_end());
            self.output.push('\n');
        }
    }
}

/// Whether the trivia is a comment at the end of a line with something else.
pub(crate) fn is_trailing_comment(trivia: &Trivia) -> bool {
    trivia.is_trailing && matches!(trivia.kind, TriviaKind::LineComment(_))
}
