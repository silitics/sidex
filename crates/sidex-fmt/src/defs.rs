//! Formatting of definitions.

use sidex_syntax::Trivia;
use sidex_syntax::ast;

use crate::printer::Printer;

/// A field or a case.
struct Member<'a> {
    docs: &'a ast::Docs,
    attrs: &'a [ast::Attr],
    /// The name and the type.
    text: String,
    start: usize,
    end: usize,
}

impl<'a> Printer<'a> {
    /// Prints definitions, each with its trivia.
    ///
    /// Definitions are only separated if they are in the source or if there is a comment
    /// before or in the first line of the second one.
    pub(crate) fn defs(&mut self, defs: &[(&ast::Def, &'a [Trivia])]) {
        for (def, trivia) in defs {
            self.set_trivia(trivia);
            if self.has_comment_before(head_end(def)) {
                self.separate();
            }
            self.trivia_before(def.span.start);
            self.def(def);
            self.trailing_comment(usize::MAX);
        }
    }

    fn def(&mut self, def: &ast::Def) {
        let end = def.span.end;
        self.docs(&def.docs);
        self.attrs("#", &def.attrs);
        self.comments_before(head_end(def));
        let mut head = format!("{} {}", def.kind.keyword(), def.name);
        if !def.vars.is_empty() {
            let vars = def.vars.iter().map(|var| var.as_str()).collect::<Vec<_>>();
            head.push_str(&format!("<{}>", vars.join(", ")));
        }
        match &def.kind {
            ast::DefKind::Alias(typ) | ast::DefKind::Wrapper(typ) => {
                self.line(format_args!("{head}: {typ}"));
            }
            ast::DefKind::Opaque => self.line(head),
            ast::DefKind::Record(fields) => {
                let members = fields.iter().map(Member::from_field).collect::<Vec<_>>();
                self.members(&head, &members, end);
            }
            ast::DefKind::Variant(cases) => {
                let members = cases.iter().map(Member::from_case).collect::<Vec<_>>();
                self.members(&head, &members, end);
            }
        }
    }

    /// Prints a block with the members of a definition that ends at `end`.
    fn members(&mut self, head: &str, members: &[Member<'_>], end: usize) {
        if members.is_empty() && !self.has_comment_before(end) {
            // Skip blank lines so that a comment after the block comes next.
            self.comments_before(end);
            self.line(format_args!("{head} {{}}"));
            return;
        }
        let start_of = |idx: usize| members.get(idx).map_or(end, |member| member.start);
        self.line(format_args!("{head} {{"));
        self.trailing_comment(start_of(0));
        self.start_block();
        for (idx, member) in members.iter().enumerate() {
            self.trivia_before(member.start);
            self.docs(member.docs);
            self.attrs("#", member.attrs);
            self.comments_before(member.end);
            self.line(format_args!("{},", member.text));
            self.trailing_comment(start_of(idx + 1));
        }
        self.trivia_before(end);
        self.end_block();
        self.line("}");
    }

    fn docs(&mut self, docs: &ast::Docs) {
        for line in &docs.lines {
            self.comments_before(line.span.start);
            self.line(format_args!("///{}", line.text));
        }
    }
}

/// The end of the part of `def` that is printed on a single line, without the opening
/// brace.
fn head_end(def: &ast::Def) -> usize {
    match def.kind {
        ast::DefKind::Record(_) | ast::DefKind::Variant(_) => def.name.span.end,
        ast::DefKind::Alias(_) | ast::DefKind::Opaque | ast::DefKind::Wrapper(_) => def.span.end,
    }
}

impl<'a> Member<'a> {
    fn from_field(field: &'a ast::Field) -> Self {
        let marker = if field.is_optional { "?" } else { "" };
        Self {
            docs: &field.docs,
            attrs: &field.attrs,
            text: format!("{}{marker}: {}", field.name, field.typ),
            start: field.span.start,
            end: field.span.end,
        }
    }

    fn from_case(case: &'a ast::Case) -> Self {
        Self {
            docs: &case.docs,
            attrs: &case.attrs,
            text: match &case.typ {
                Some(typ) => format!("{}: {typ}", case.name),
                None => case.name.to_string(),
            },
            start: case.span.start,
            end: case.span.end,
        }
    }
}
