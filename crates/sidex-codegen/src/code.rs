//! Code fragments, their composition, and their rendering.

use std::borrow::Cow;
use std::fmt;

/// A fragment of generated code.
///
/// Templates of [`quote!`](crate::quote!) produce fragments and interpolate
/// them. The [`Display`](fmt::Display) implementation renders the fragment.
/// Rendered lines never consist of spaces only.
#[derive(Clone, Debug, Default)]
pub struct Code {
    parts: Vec<Part>,
}

/// A part of a [`Code`] fragment.
#[derive(Clone, Debug)]
enum Part {
    /// Text without line breaks, which is never empty.
    Text(Cow<'static, str>),
    /// A line break.
    Newline,
    /// A fragment whose lines are indented by the given number of columns.
    ///
    /// If the fragment does not start a line, then the indentation applies from
    /// its second line on.
    Indented(usize, Code),
}

impl Code {
    /// Creates an empty fragment.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the fragment renders to nothing.
    fn is_empty(&self) -> bool {
        self.parts.iter().all(|part| {
            match part {
                Part::Text(_) | Part::Newline => false,
                Part::Indented(_, code) => code.is_empty(),
            }
        })
    }

    /// Whether the last character of the fragment is a line break.
    fn ends_with_newline(&self) -> bool {
        self.parts
            .iter()
            .rev()
            .find_map(|part| {
                match part {
                    Part::Text(_) => Some(false),
                    Part::Newline => Some(true),
                    Part::Indented(_, code) if code.is_empty() => None,
                    Part::Indented(_, code) => Some(code.ends_with_newline()),
                }
            })
            .unwrap_or(false)
    }

    fn push(&mut self, text: Cow<'static, str>) {
        if !text.is_empty() {
            self.parts.push(Part::Text(text));
        }
    }
}

/// Functions that the expansion of [`quote!`](crate::quote!) calls.
#[doc(hidden)]
impl Code {
    /// Appends text, which must not contain line breaks.
    pub fn push_text(&mut self, text: &'static str) {
        debug_assert!(!text.contains('\n'));
        self.push(Cow::Borrowed(text));
    }

    /// Appends a line break.
    pub fn push_newline(&mut self) {
        self.parts.push(Part::Newline);
    }

    /// Appends a fragment whose lines start at the given column.
    pub fn push_code(&mut self, column: usize, code: Code) {
        self.parts.push(Part::Indented(column, code));
    }

    /// Appends the items without line breaks between them.
    pub fn push_inline(&mut self, separator: &'static str, items: impl Iterator<Item = Code>) {
        for (idx, item) in items.enumerate() {
            if idx != 0 {
                self.push_text(separator);
            }
            self.push_code(0, item);
        }
    }

    /// Appends the items with a line break between them.
    pub fn push_lines(
        &mut self,
        column: usize,
        separator: &'static str,
        items: impl Iterator<Item = Code>,
    ) {
        for (idx, item) in items.enumerate() {
            if idx != 0 {
                self.push_text(separator);
                self.push_newline();
            }
            self.push_code(column, item);
        }
    }

    /// Appends the items with a line break after each.
    ///
    /// The last item does not receive an additional line break if it already ends
    /// with one.
    pub fn push_block(
        &mut self,
        column: usize,
        separator: &'static str,
        items: impl Iterator<Item = Code>,
    ) {
        let items = items.collect::<Vec<_>>();
        let Some(last) = items.last() else {
            return;
        };
        let is_terminated = last.ends_with_newline();
        self.push_lines(column, separator, items.into_iter());
        if !is_terminated {
            self.push_newline();
        }
    }
}

impl From<&str> for Code {
    fn from(text: &str) -> Self {
        let mut code = Self::new();
        for (idx, line) in text.split('\n').enumerate() {
            if idx != 0 {
                code.push_newline();
            }
            code.push(Cow::Owned(line.to_owned()));
        }
        code
    }
}

impl From<String> for Code {
    fn from(text: String) -> Self {
        Self::from(text.as_str())
    }
}

/// A value that templates can interpolate.
pub trait ToCode {
    /// The fragment to insert into the template.
    fn to_code(&self) -> Code;
}

impl ToCode for Code {
    fn to_code(&self) -> Code {
        self.clone()
    }
}

impl ToCode for str {
    fn to_code(&self) -> Code {
        Code::from(self)
    }
}

impl ToCode for String {
    fn to_code(&self) -> Code {
        self.as_str().to_code()
    }
}

impl<T: ToCode + ?Sized> ToCode for &T {
    fn to_code(&self) -> Code {
        (*self).to_code()
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut renderer = Renderer {
            f,
            indent: 0,
            line: Line::Blank(Some(0)),
        };
        renderer.code(self)
    }
}

/// Writes fragments with the indentation of the fragments surrounding them.
struct Renderer<'r, 'f> {
    f: &'r mut fmt::Formatter<'f>,
    /// Indentation of new lines.
    indent: usize,
    /// The current line.
    line: Line,
}

/// State of a line.
#[derive(Clone, Copy)]
enum Line {
    /// No text besides the given number of spaces, which have not been written.
    ///
    /// The number is unknown right after a line break because the first text of
    /// the line can belong to an indented fragment.
    Blank(Option<usize>),
    /// The line contains text.
    Started,
}

impl Renderer<'_, '_> {
    fn code(&mut self, code: &Code) -> fmt::Result {
        for part in &code.parts {
            match part {
                Part::Text(text) => self.text(text)?,
                Part::Newline => {
                    self.f.write_str("\n")?;
                    self.line = Line::Blank(None);
                }
                Part::Indented(columns, code) => {
                    self.indent += columns;
                    self.code(code)?;
                    self.indent -= columns;
                }
            }
        }
        Ok(())
    }

    fn text(&mut self, text: &str) -> fmt::Result {
        if let Line::Blank(spaces) = self.line {
            let spaces = spaces.unwrap_or(self.indent);
            if text.bytes().all(|byte| byte == b' ') {
                self.line = Line::Blank(Some(spaces + text.len()));
                return Ok(());
            }
            write!(self.f, "{:spaces$}", "")?;
            self.line = Line::Started;
        }
        self.f.write_str(text)
    }
}
