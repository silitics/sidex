//! Recursive descent parser for Sidex schemas.
//!
//! [`parse`] turns tokens into a syntax tree. Methods of [`Parser`] that return an
//! `Option` return `None` after they reported an error. The parser then continues with
//! the next element of the surrounding list, or else with the next item.

use sidex_diagnostics::Diagnostic;
use sidex_ir as ir;

use crate::ast;
use crate::tokens::Delimiter;
use crate::tokens::DocKind;
use crate::tokens::Punctuation;
use crate::tokens::Token;
use crate::tokens::TokenKind;

/// The maximal depth of nested types, attributes, and imports.
///
/// The limit protects the parser and everything that walks over syntax trees from
/// overflowing the stack.
const MAX_DEPTH: usize = 128;

/// Parses the tokens of the source `src`, which ends at position `end`.
pub(crate) fn parse(src: ir::SourceIdx, tokens: Vec<Token>, end: usize) -> ast::Schema {
    let mut parser = Parser {
        src,
        group_ends: group_ends(&tokens),
        tokens,
        end,
        pos: 0,
        depth: 0,
        last_error: None,
        is_recovering: false,
    };
    parser.schema()
}

struct Parser {
    src: ir::SourceIdx,
    tokens: Vec<Token>,
    /// For each token that opens a group with balanced delimiters, the index after it.
    group_ends: Vec<Option<usize>>,
    /// The position of the end of the source.
    end: usize,
    /// The index of the next token.
    pos: usize,
    /// The number of [nested](Self::nested) constructs around the next token.
    depth: usize,
    /// The index of the token of the last error.
    ///
    /// Further errors at the same token are consequences of the first one.
    last_error: Option<usize>,
    /// Whether an error occurred since the last item keyword.
    ///
    /// Tokens before the next item are then likely remains of the invalid item.
    is_recovering: bool,
}

/// The keyword of an item.
#[derive(Clone, Copy)]
enum ItemKeyword {
    Import,
    Def(DefKeyword),
}

/// The keyword of a definition.
#[derive(Clone, Copy)]
enum DefKeyword {
    Alias,
    Opaque,
    Record,
    Variant,
    Wrapper,
}

impl ItemKeyword {
    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "import" => Self::Import,
            "alias" => Self::Def(DefKeyword::Alias),
            "opaque" => Self::Def(DefKeyword::Opaque),
            "record" => Self::Def(DefKeyword::Record),
            "variant" => Self::Def(DefKeyword::Variant),
            "wrapper" => Self::Def(DefKeyword::Wrapper),
            _ => return None,
        })
    }
}

/// Items and their members.
impl Parser {
    fn schema(&mut self) -> ast::Schema {
        let docs = self.docs(DocKind::Inner);
        let attrs = self.schema_attrs();
        let mut items = Vec::new();
        while self.peek().is_some() {
            let start = self.pos;
            items.extend(self.item());
            if self.pos == start {
                self.pos += 1;
            }
        }
        ast::Schema { docs, attrs, items }
    }

    fn item(&mut self) -> Option<ast::Item> {
        let start = self.pos;
        let docs = self.docs(DocKind::Outer);
        let attrs = self.attrs();
        let keyword = match self.peek() {
            Some(TokenKind::Identifier(name)) => ItemKeyword::from_name(name),
            _ => None,
        };
        let Some(keyword) = keyword else {
            if !self.is_recovering {
                self.error(if self.pos == start {
                    "Expected a definition or an import."
                } else {
                    "Expected a definition."
                });
            }
            return None;
        };
        self.is_recovering = false;
        match keyword {
            ItemKeyword::Import => {
                if self.pos != start {
                    self.error("Imports cannot have documentation or attributes.");
                }
                let start = self.pos;
                self.pos += 1;
                let tree = self.import_tree()?;
                let span = self.span_since(start);
                Some(ast::Item::Import(ast::Import { tree, span }))
            }
            ItemKeyword::Def(keyword) => {
                self.pos += 1;
                let name = self.identifier()?;
                let vars = self.angle_list(Self::identifier);
                let kind = self.def_kind(keyword);
                Some(ast::Item::Def(ast::Def {
                    docs,
                    attrs,
                    name,
                    vars,
                    kind,
                    span: self.span_since(start),
                }))
            }
        }
    }

    /// Parses what follows the name and the type variables of a definition.
    fn def_kind(&mut self, keyword: DefKeyword) -> ast::DefKind {
        match keyword {
            DefKeyword::Alias => {
                self.expect(&TokenKind::Punctuation(Punctuation::Colon));
                ast::DefKind::Alias(self.type_expr())
            }
            DefKeyword::Opaque => ast::DefKind::Opaque,
            DefKeyword::Record => ast::DefKind::Record(self.list(Delimiter::Brace, Self::field)),
            DefKeyword::Variant => ast::DefKind::Variant(self.list(Delimiter::Brace, Self::case)),
            DefKeyword::Wrapper => {
                self.expect(&TokenKind::Punctuation(Punctuation::Colon));
                ast::DefKind::Wrapper(self.type_expr())
            }
        }
    }

    fn field(&mut self) -> Option<ast::Field> {
        let start = self.pos;
        let docs = self.docs(DocKind::Outer);
        let attrs = self.attrs();
        let name = self.identifier()?;
        let is_optional = self.eat(Punctuation::QuestionMark);
        self.expect(&TokenKind::Punctuation(Punctuation::Colon));
        let typ = self.type_expr();
        Some(ast::Field {
            docs,
            attrs,
            name,
            is_optional,
            typ,
            span: self.span_since(start),
        })
    }

    fn case(&mut self) -> Option<ast::Case> {
        let start = self.pos;
        let docs = self.docs(DocKind::Outer);
        let attrs = self.attrs();
        let name = self.identifier()?;
        let typ = self.eat(Punctuation::Colon).then(|| self.type_expr());
        Some(ast::Case {
            docs,
            attrs,
            name,
            typ,
            span: self.span_since(start),
        })
    }

    fn import_tree(&mut self) -> Option<ast::ImportTree> {
        if self.eat(Punctuation::Asterisk) {
            return Some(ast::ImportTree::Wildcard);
        }
        self.nested(Self::import_path)
    }

    /// Parses an import tree that starts with a path.
    fn import_path(&mut self) -> Option<ast::ImportTree> {
        let is_absolute = self.eat_path_separator();
        let mut path = ast::Path {
            is_absolute,
            segments: vec![self.identifier()?],
        };
        while self.eat_path_separator() {
            if self.eat(Punctuation::Asterisk) {
                let trees = vec![ast::ImportTree::Wildcard];
                return Some(ast::ImportTree::Group { path, trees });
            }
            if self.at(&TokenKind::Open(Delimiter::Brace)) {
                let trees = self.list(Delimiter::Brace, Self::import_tree);
                return Some(ast::ImportTree::Group { path, trees });
            }
            path.segments.push(self.identifier()?);
        }
        Some(ast::ImportTree::Path(path))
    }

    /// Parses the lines of documentation of the given kind.
    fn docs(&mut self, kind: DocKind) -> ast::Docs {
        let mut lines = Vec::new();
        while let Some(token) = self.tokens.get(self.pos)
            && let TokenKind::Doc(token_kind, text) = &token.kind
            && *token_kind == kind
        {
            lines.push(ast::DocLine {
                text: text.clone(),
                span: token.span.clone(),
            });
            self.pos += 1;
        }
        ast::Docs { lines }
    }
}

/// Types, attributes, and names.
impl Parser {
    /// Parses a type, which is [`ast::TypeKind::Missing`] if there is none.
    fn type_expr(&mut self) -> ast::TypeExpr {
        let start = self.pos;
        let kind = self.nested(|parser| {
            if parser.at(&TokenKind::Open(Delimiter::Bracket)) {
                return Some(parser.collection_type());
            }
            let path = parser.path()?;
            let args = parser.angle_list(|parser| Some(parser.type_expr()));
            Some(ast::TypeKind::Instance { path, args })
        });
        ast::TypeExpr {
            kind: kind.unwrap_or(ast::TypeKind::Missing),
            span: if self.pos == start {
                self.next_span()
            } else {
                self.span_since(start)
            },
        }
    }

    /// Parses a type `[T]` or `[K: V]`.
    fn collection_type(&mut self) -> ast::TypeKind {
        self.pos += 1;
        let first = Box::new(self.type_expr());
        let kind = if self.eat(Punctuation::Colon) {
            let value = Box::new(self.type_expr());
            ast::TypeKind::Map { key: first, value }
        } else {
            ast::TypeKind::Sequence(first)
        };
        self.expect(&TokenKind::Close(Delimiter::Bracket));
        kind
    }

    /// Parses attributes `#[…]`.
    fn attrs(&mut self) -> Vec<ast::Attr> {
        let mut attrs = Vec::new();
        while self.eat(Punctuation::Hash) {
            attrs.extend(self.bracketed_attr());
        }
        attrs
    }

    /// Parses attributes `#![…]`.
    fn schema_attrs(&mut self) -> Vec<ast::Attr> {
        const MARKER: [TokenKind; 2] = [
            TokenKind::Punctuation(Punctuation::Hash),
            TokenKind::Punctuation(Punctuation::ExclamationMark),
        ];
        let mut attrs = Vec::new();
        while let Some(tokens) = self.tokens.get(self.pos..self.pos + 2)
            && tokens.iter().map(|token| &token.kind).eq(&MARKER)
        {
            self.pos += 2;
            attrs.extend(self.bracketed_attr());
        }
        attrs
    }

    /// Parses the part `[…]` of an attribute.
    fn bracketed_attr(&mut self) -> Option<ast::Attr> {
        self.expect(&TokenKind::Open(Delimiter::Bracket));
        let attr = self.attr();
        self.expect(&TokenKind::Close(Delimiter::Bracket));
        attr
    }

    /// Parses the content of an attribute, an argument, or a value.
    fn attr(&mut self) -> Option<ast::Attr> {
        let start = self.pos;
        let kind = self.nested(Self::attr_kind)?;
        let span = self.span_since(start);
        Some(ast::Attr { kind, span })
    }

    fn attr_kind(&mut self) -> Option<ast::AttrKind> {
        if !self.at_path() {
            return self.token_tree().map(ast::AttrKind::Tokens);
        }
        let path = self.path()?;
        Some(if self.eat(Punctuation::Equals) {
            let value = Box::new(self.attr()?);
            ast::AttrKind::Assign { path, value }
        } else if self.at(&TokenKind::Open(Delimiter::Parenthesis)) {
            let args = self.list(Delimiter::Parenthesis, Self::attr);
            ast::AttrKind::List { path, args }
        } else {
            ast::AttrKind::Path(path)
        })
    }

    /// Parses a token or a group with balanced delimiters.
    fn token_tree(&mut self) -> Option<ast::TokenStream> {
        let end = match self.peek() {
            Some(TokenKind::Open(_)) => {
                let end = self.group_ends[self.pos];
                if end.is_none() {
                    self.error("Unclosed delimiter.");
                }
                end?
            }
            Some(TokenKind::Close(_)) | None => {
                self.error("Expected an attribute or a value.");
                return None;
            }
            Some(_) => self.pos + 1,
        };
        let tokens = self.tokens[self.pos..end].to_vec();
        for token in &tokens {
            if let TokenKind::Doc(..) = token.kind {
                self.error("Attributes cannot contain documentation.");
            }
            self.pos += 1;
        }
        Some(ast::TokenStream(tokens))
    }

    fn path(&mut self) -> Option<ast::Path> {
        let is_absolute = self.eat_path_separator();
        let mut segments = vec![self.identifier()?];
        while self.eat_path_separator() {
            segments.push(self.identifier()?);
        }
        Some(ast::Path {
            is_absolute,
            segments,
        })
    }

    /// Whether a path comes next.
    fn at_path(&self) -> bool {
        matches!(self.peek(), Some(TokenKind::Identifier(_))) || self.at_path_separator()
    }

    fn identifier(&mut self) -> Option<ast::Identifier> {
        if let Some(token) = self.tokens.get(self.pos)
            && let TokenKind::Identifier(name) = &token.kind
        {
            self.pos += 1;
            return Some(ast::Identifier {
                name: name.clone(),
                span: token.span.clone(),
            });
        }
        self.error("Expected an identifier.");
        None
    }
}

/// Lists and single tokens.
impl Parser {
    /// Parses elements separated by commas between delimiters.
    fn list<T>(
        &mut self,
        delimiter: Delimiter,
        element: impl Fn(&mut Self) -> Option<T>,
    ) -> Vec<T> {
        if !self.expect(&TokenKind::Open(delimiter)) {
            return Vec::new();
        }
        self.elements(&TokenKind::Close(delimiter), element)
    }

    /// Parses elements separated by commas between `<` and `>` if `<` comes next.
    fn angle_list<T>(&mut self, element: impl Fn(&mut Self) -> Option<T>) -> Vec<T> {
        if !self.eat(Punctuation::AngleOpen) {
            return Vec::new();
        }
        self.elements(&TokenKind::Punctuation(Punctuation::AngleClose), element)
    }

    /// Parses elements separated by commas up to and including `end`.
    ///
    /// Skips tokens up to the next comma or `end` after an invalid element.
    fn elements<T>(&mut self, end: &TokenKind, element: impl Fn(&mut Self) -> Option<T>) -> Vec<T> {
        let comma = TokenKind::Punctuation(Punctuation::Comma);
        let mut elements = Vec::new();
        while !self.at(end) && self.peek().is_some() {
            elements.extend(element(self));
            if !self.at(end) && !self.at(&comma) {
                self.error(&format!("Expected `,` or `{end}`."));
            }
            while !self.at(end) && !self.at(&comma) && self.peek().is_some() {
                self.pos = self.group_ends[self.pos].unwrap_or(self.pos + 1);
            }
            self.eat(Punctuation::Comma);
        }
        self.expect(end);
        elements
    }

    /// Parses something that can contain itself up to the maximal depth.
    fn nested<T>(&mut self, parse: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        if self.depth == MAX_DEPTH {
            self.error("This is nested too deeply.");
            return None;
        }
        self.depth += 1;
        let result = parse(self);
        self.depth -= 1;
        result
    }

    fn peek(&self) -> Option<&TokenKind> {
        self.tokens.get(self.pos).map(|token| &token.kind)
    }

    /// Whether the next token is of the given kind.
    fn at(&self, kind: &TokenKind) -> bool {
        self.peek() == Some(kind)
    }

    /// Consumes the next token if it is the given punctuation.
    fn eat(&mut self, punctuation: Punctuation) -> bool {
        let is_next = self.at(&TokenKind::Punctuation(punctuation));
        if is_next {
            self.pos += 1;
        }
        is_next
    }

    /// Consumes the next token if it is of the given kind or else reports an error.
    ///
    /// Returns whether it was.
    fn expect(&mut self, kind: &TokenKind) -> bool {
        let is_next = self.at(kind);
        if is_next {
            self.pos += 1;
        } else {
            self.error(&format!("Expected `{kind}`."));
        }
        is_next
    }

    /// Whether `::` comes next.
    fn at_path_separator(&self) -> bool {
        const COLON: TokenKind = TokenKind::Punctuation(Punctuation::Colon);
        matches!(
            self.tokens.get(self.pos..self.pos + 2),
            Some([first, second]) if first.is_joined && first.kind == COLON && second.kind == COLON
        )
    }

    /// Consumes `::` if it comes next.
    fn eat_path_separator(&mut self) -> bool {
        let is_next = self.at_path_separator();
        if is_next {
            self.pos += 2;
        }
        is_next
    }

    /// The span from the token at index `start` to the last consumed token.
    fn span_since(&self, start: usize) -> ir::Span {
        let start = self.tokens[start].span.start;
        let end = self.tokens[self.pos - 1].span.end;
        ir::Span::new(self.src, start, end)
    }

    /// The span of the next token, which is empty at the end of the text.
    fn next_span(&self) -> ir::Span {
        match self.tokens.get(self.pos) {
            Some(token) => token.span.clone(),
            None => ir::Span::new(self.src, self.end, self.end),
        }
    }

    /// Reports an error at the next token, unless there already is one.
    fn error(&mut self, message: &str) {
        self.is_recovering = true;
        if self.last_error.replace(self.pos) == Some(self.pos) {
            return;
        }
        Diagnostic::error(message)
            .with_labeled_span(Some(self.next_span()), message)
            .emit();
    }
}

/// Finds the ends of all groups with balanced delimiters.
///
/// The result contains for every token the index after the group that it opens.
fn group_ends(tokens: &[Token]) -> Vec<Option<usize>> {
    let mut ends = vec![None; tokens.len()];
    let mut unclosed = Vec::new();
    for (idx, token) in tokens.iter().enumerate() {
        match token.kind {
            TokenKind::Open(delimiter) => unclosed.push((idx, delimiter)),
            TokenKind::Close(delimiter) => {
                match unclosed.pop() {
                    Some((start, opened)) if opened == delimiter => ends[start] = Some(idx + 1),
                    // None of the groups around the wrong delimiter are balanced.
                    _ => unclosed.clear(),
                }
            }
            _ => {}
        }
    }
    ends
}
