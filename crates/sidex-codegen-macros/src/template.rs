//! Parser for templates.

/// A fragment of a template.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Fragment {
    /// Text without line breaks.
    Text(String),
    /// A line break.
    Newline,
    /// A variable `@name`.
    Variable {
        name: String,
        /// Column of the `@`.
        column: usize,
    },
    /// An iteration `@(…)`.
    Iteration(Iteration),
}

/// An iteration `@(…)`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Iteration {
    /// The fragments to repeat.
    pub(crate) body: Vec<Fragment>,
    /// Text between the repetitions.
    pub(crate) separator: String,
    /// Arrangement of the repetitions.
    pub(crate) layout: Layout,
    /// Column of the `@`.
    pub(crate) column: usize,
}

/// Arrangement of the repetitions of an [`Iteration`].
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    /// All repetitions share a line.
    Inline,
    /// There is a line break between the repetitions.
    Lines,
    /// There is a line break after each repetition.
    ///
    /// Applies to iterations that are alone on a line between two others. The
    /// template does not contain their indentation and the line break after them,
    /// so that nothing remains of an iteration without items.
    Block,
}

/// Parses a template.
///
/// Fails with a message if the syntax is invalid.
pub(crate) fn parse(template: &str) -> Result<Vec<Fragment>, &'static str> {
    let template = dedent(template);
    let mut parser = Parser {
        remaining: &template,
        column: 0,
    };
    parser.fragments(false)
}

/// Removes the line breaks next to the quotes and the common indentation.
fn dedent(template: &str) -> String {
    let template = template.strip_prefix('\n').unwrap_or(template);
    let template = match template.rsplit_once('\n') {
        Some((template, last)) if last.trim().is_empty() => template,
        _ => template,
    };
    let indent = template
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    template
        .lines()
        .map(|line| line.get(indent..).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}

struct Parser<'t> {
    /// The rest of the template.
    remaining: &'t str,
    /// Column of the next character, which starts at zero for the body of an
    /// iteration.
    column: usize,
}

impl Parser<'_> {
    /// Parses fragments up to the end of the template or, in the body of an
    /// iteration, up to the closing parenthesis.
    fn fragments(&mut self, in_iteration: bool) -> Result<Vec<Fragment>, &'static str> {
        let mut fragments = Vec::new();
        while let Some(next) = self.remaining.chars().next() {
            match next {
                ')' if in_iteration => break,
                '\n' => {
                    self.take(1);
                    self.column = 0;
                    fragments.push(Fragment::Newline);
                }
                '@' => fragments.push(self.placeholder()?),
                _ => {
                    let end = |c| matches!(c, '@' | '\n') || (in_iteration && c == ')');
                    let text = self.take_until(end);
                    fragments.push(Fragment::Text(text));
                }
            }
        }
        Ok(with_blocks(fragments))
    }

    /// Parses what an `@` introduces.
    fn placeholder(&mut self) -> Result<Fragment, &'static str> {
        let column = self.column;
        self.take(1);
        if self.eat('@') {
            return Ok(Fragment::Text("@".to_owned()));
        }
        if self.eat('(') {
            return self.iteration(column).map(Fragment::Iteration);
        }
        let name = self.take_until(|c: char| c != '_' && !c.is_ascii_alphanumeric());
        if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
            return Err("expected a variable name, `(`, or `@` after `@`");
        }
        Ok(Fragment::Variable { name, column })
    }

    /// Parses the rest of an iteration after its opening parenthesis.
    fn iteration(&mut self, column: usize) -> Result<Iteration, &'static str> {
        let outer_column = std::mem::replace(&mut self.column, 0);
        let body = self.fragments(true)?;
        // The rendered length of the body is unknown, so what follows the
        // iteration aligns as if the body were empty.
        self.column = outer_column;
        if !self.eat(')') {
            return Err("missing `)` after `@(`");
        }
        let separator = self.take_until(|c| matches!(c, '*' | '+'));
        let layout = if self.eat('*') {
            Layout::Lines
        } else if self.eat('+') {
            Layout::Inline
        } else {
            return Err("missing `*` or `+` after `@(…)`");
        };
        Ok(Iteration {
            body,
            separator,
            layout,
            column,
        })
    }

    /// Consumes the next character if it is `expected`.
    fn eat(&mut self, expected: char) -> bool {
        let is_next = self.remaining.starts_with(expected);
        if is_next {
            self.take(expected.len_utf8());
        }
        is_next
    }

    /// Consumes the characters before the first one that `is_end` accepts.
    fn take_until(&mut self, is_end: impl Fn(char) -> bool) -> String {
        let end = self.remaining.find(is_end).unwrap_or(self.remaining.len());
        self.take(end).to_owned()
    }

    /// Consumes `len` bytes, which must not include a line break.
    fn take(&mut self, len: usize) -> &str {
        let (taken, remaining) = self.remaining.split_at(len);
        self.remaining = remaining;
        self.column += taken.chars().count();
        taken
    }
}

/// Turns the iterations that are alone on a line between two others into blocks.
fn with_blocks(fragments: Vec<Fragment>) -> Vec<Fragment> {
    let mut lines = vec![Vec::new()];
    for fragment in fragments {
        match fragment {
            Fragment::Newline => lines.push(Vec::new()),
            _ => lines.last_mut().expect("never empty").push(fragment),
        }
    }
    let last_line = lines.len() - 1;
    let mut fragments = Vec::new();
    for (idx, mut line) in lines.into_iter().enumerate() {
        let indentation = line
            .iter()
            .take_while(|part| matches!(part, Fragment::Text(text) if text.trim().is_empty()))
            .count();
        if (1..last_line).contains(&idx)
            && let [Fragment::Iteration(iteration)] = &mut line[indentation..]
            && iteration.layout == Layout::Lines
        {
            iteration.layout = Layout::Block;
            fragments.extend(line.pop());
            continue;
        }
        fragments.append(&mut line);
        if idx != last_line {
            fragments.push(Fragment::Newline);
        }
    }
    fragments
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Columns count from the start of the line, or of the body in an iteration.
    #[test]
    fn placeholders_have_columns() {
        let fragments = parse("a\n  @(é @b), * @c").unwrap();
        let expected = [
            Fragment::Text("a".to_owned()),
            Fragment::Newline,
            Fragment::Text("  ".to_owned()),
            Fragment::Iteration(Iteration {
                body: vec![
                    Fragment::Text("é ".to_owned()),
                    Fragment::Variable {
                        name: "b".to_owned(),
                        column: 2,
                    },
                ],
                separator: ", ".to_owned(),
                layout: Layout::Lines,
                column: 2,
            }),
            Fragment::Text(" ".to_owned()),
            Fragment::Variable {
                name: "c".to_owned(),
                column: 9,
            },
        ];
        assert_eq!(fragments, expected);
    }

    /// Incomplete placeholders are errors.
    #[test]
    fn invalid_syntax_is_rejected() {
        for (template, message) in [
            ("@", "expected a variable name, `(`, or `@` after `@`"),
            ("@1", "expected a variable name, `(`, or `@` after `@`"),
            ("@(@a", "missing `)` after `@(`"),
            ("@(@a)", "missing `*` or `+` after `@(…)`"),
        ] {
            assert_eq!(parse(template), Err(message), "{template}");
        }
    }
}
