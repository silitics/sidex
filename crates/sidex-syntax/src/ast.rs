//! Abstract syntax tree of Sidex schemas.
//!
//! The root of the tree is a [`Schema`]. Names are not resolved, so a [`Path`] is just
//! a list of identifiers.

use std::fmt;
use std::iter;
use std::ops::Deref;
use std::sync::Arc;

use sidex_ir as ir;

use crate::tokens::Token;

/// A schema.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Schema {
    /// The documentation of the schema.
    pub docs: Docs,
    /// The attributes `#![…]` of the schema.
    pub attrs: Vec<Attr>,
    /// The items of the schema.
    pub items: Vec<Item>,
}

/// An item of a schema.
#[derive(Clone, Debug)]
pub enum Item {
    /// An import directive.
    Import(Import),
    /// A definition.
    Def(Def),
}

impl Item {
    /// The span of the item including its documentation and attributes.
    pub fn span(&self) -> &ir::Span {
        match self {
            Self::Import(import) => &import.span,
            Self::Def(def) => &def.span,
        }
    }
}

/// An import directive.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Import {
    /// The tree of paths to import.
    pub tree: ImportTree,
    /// The span of the directive.
    pub span: ir::Span,
}

impl Import {
    /// The paths that the directive imports, where groups are expanded.
    pub fn paths(&self) -> Vec<ImportPath<'_>> {
        let mut paths = Vec::new();
        self.tree.collect_paths(&ImportPath::default(), &mut paths);
        paths
    }
}

/// An import tree.
#[derive(Clone, Debug)]
pub enum ImportTree {
    /// A path to a bundle, a schema, or a definition.
    Path(Path),
    /// A wildcard `*`.
    Wildcard,
    /// A group `path::{…}`. The path `path::*` is a group with a single wildcard.
    Group {
        /// The path that the trees are relative to.
        path: Path,
        /// The trees between the braces.
        trees: Vec<ImportTree>,
    },
}

impl ImportTree {
    /// Collects the paths of the leaves, which are relative to `parent`.
    fn collect_paths<'t>(&'t self, parent: &ImportPath<'t>, paths: &mut Vec<ImportPath<'t>>) {
        match self {
            Self::Path(path) => paths.push(parent.join(path)),
            Self::Wildcard => {
                paths.push(ImportPath {
                    is_wildcard: true,
                    ..parent.clone()
                });
            }
            Self::Group { path, trees } => {
                let parent = parent.join(path);
                for tree in trees {
                    tree.collect_paths(&parent, paths);
                }
            }
        }
    }
}

/// A single path of an [`Import`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ImportPath<'t> {
    /// Whether the path starts with `::`.
    pub is_absolute: bool,
    /// The segments of the path without a trailing wildcard.
    pub segments: Vec<&'t Identifier>,
    /// Whether the path ends with a wildcard.
    pub is_wildcard: bool,
}

impl<'t> ImportPath<'t> {
    fn join(&self, path: &'t Path) -> Self {
        if path.is_absolute {
            return Self::default().join_segments(path, true);
        }
        self.clone().join_segments(path, self.is_absolute)
    }

    fn join_segments(mut self, path: &'t Path, is_absolute: bool) -> Self {
        self.segments.extend(&path.segments);
        self.is_absolute = is_absolute;
        self
    }
}

impl fmt::Display for ImportPath<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt_path(f, self.is_absolute, self.segments.iter().copied())?;
        if self.is_wildcard {
            f.write_str("::*")?;
        }
        Ok(())
    }
}

/// A definition.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Def {
    /// The documentation of the definition.
    pub docs: Docs,
    /// The attributes of the definition.
    pub attrs: Vec<Attr>,
    /// The name of the definition.
    pub name: Identifier,
    /// The type variables of the definition.
    pub vars: Vec<Identifier>,
    /// The kind of the definition.
    pub kind: DefKind,
    /// The span of the definition including its documentation and attributes.
    pub span: ir::Span,
}

/// A kind of definition.
#[derive(Clone, Debug)]
pub enum DefKind {
    /// `alias Name: Type` with the aliased type.
    Alias(TypeExpr),
    /// `opaque Name`.
    Opaque,
    /// `record Name { … }` with its fields.
    Record(Vec<Field>),
    /// `variant Name { … }` with its cases.
    Variant(Vec<Case>),
    /// `wrapper Name: Type` with the wrapped type.
    Wrapper(TypeExpr),
}

impl DefKind {
    /// The keyword introducing definitions of this kind.
    pub fn keyword(&self) -> &'static str {
        match self {
            Self::Alias(_) => "alias",
            Self::Opaque => "opaque",
            Self::Record(_) => "record",
            Self::Variant(_) => "variant",
            Self::Wrapper(_) => "wrapper",
        }
    }
}

/// A field of a record.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Field {
    /// The documentation of the field.
    pub docs: Docs,
    /// The attributes of the field.
    pub attrs: Vec<Attr>,
    /// The name of the field.
    pub name: Identifier,
    /// Whether the field is optional.
    pub is_optional: bool,
    /// The type of the field.
    pub typ: TypeExpr,
    /// The span of the field including its documentation and attributes.
    pub span: ir::Span,
}

/// A case of a variant.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Case {
    /// The documentation of the case.
    pub docs: Docs,
    /// The attributes of the case.
    pub attrs: Vec<Attr>,
    /// The name of the case.
    pub name: Identifier,
    /// The type of the payload, if there is one.
    pub typ: Option<TypeExpr>,
    /// The span of the case including its documentation and attributes.
    pub span: ir::Span,
}

/// A type expression.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct TypeExpr {
    /// The kind of the type.
    pub kind: TypeKind,
    /// The span of the expression.
    pub span: ir::Span,
}

/// A kind of [`TypeExpr`].
#[derive(Clone, Debug)]
pub enum TypeKind {
    /// A named type with type arguments, `path<…>`.
    Instance {
        /// The path of the definition or type variable.
        path: Path,
        /// The type arguments.
        args: Vec<TypeExpr>,
    },
    /// The type `[T]` of sequences.
    Sequence(Box<TypeExpr>),
    /// The type `[K: V]` of maps.
    Map {
        /// The type of the keys.
        key: Box<TypeExpr>,
        /// The type of the values.
        value: Box<TypeExpr>,
    },
    /// A placeholder for a type with a syntax error, which the parser has reported.
    Missing,
}

impl TypeExpr {
    /// Calls `visit` with the path of every named type in the expression.
    pub fn visit_paths<'t>(&'t self, visit: &mut impl FnMut(&'t Path)) {
        match &self.kind {
            TypeKind::Instance { path, args } => {
                visit(path);
                for arg in args {
                    arg.visit_paths(visit);
                }
            }
            TypeKind::Sequence(element) => element.visit_paths(visit),
            TypeKind::Map { key, value } => {
                key.visit_paths(visit);
                value.visit_paths(visit);
            }
            TypeKind::Missing => {}
        }
    }
}

impl fmt::Display for TypeExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            TypeKind::Instance { path, args } => {
                path.fmt(f)?;
                for (idx, arg) in args.iter().enumerate() {
                    f.write_str(if idx == 0 { "<" } else { ", " })?;
                    arg.fmt(f)?;
                }
                if !args.is_empty() {
                    f.write_str(">")?;
                }
                Ok(())
            }
            TypeKind::Sequence(element) => write!(f, "[{element}]"),
            TypeKind::Map { key, value } => write!(f, "[{key}: {value}]"),
            TypeKind::Missing => f.write_str("?"),
        }
    }
}

/// An attribute or an argument of one.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Attr {
    /// The kind of the attribute.
    pub kind: AttrKind,
    /// The span of the attribute without the surrounding `#[…]` or `#![…]`.
    pub span: ir::Span,
}

/// A kind of [`Attr`].
#[derive(Clone, Debug)]
pub enum AttrKind {
    /// A path like `inline`.
    Path(Path),
    /// A list like `json(rename = "x")`.
    List {
        /// The path before the parentheses.
        path: Path,
        /// The arguments between the parentheses.
        args: Vec<Attr>,
    },
    /// An assignment like `rename = "x"`.
    Assign {
        /// The path before the equals sign.
        path: Path,
        /// The value after the equals sign.
        value: Box<Attr>,
    },
    /// A literal, a punctuation character, or a group like `{ 0 <= _ }`, which includes
    /// its delimiters.
    Tokens(TokenStream),
}

/// A sequence of tokens.
#[derive(Clone, Debug)]
pub struct TokenStream(pub(crate) Vec<Token>);

impl Deref for TokenStream {
    type Target = [Token];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// A path like `::core::builtins::string`.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Path {
    /// Whether the path starts with `::`.
    pub is_absolute: bool,
    /// The segments of the path, of which there is at least one.
    pub segments: Vec<Identifier>,
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt_path(f, self.is_absolute, &self.segments)
    }
}

/// An identifier.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Identifier {
    /// The name.
    pub name: Arc<str>,
    /// The span of the identifier.
    pub span: ir::Span,
}

impl Identifier {
    /// The name.
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// The documentation of an item.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Docs {
    /// The lines of the documentation.
    pub lines: Vec<DocLine>,
}

/// A line of documentation.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct DocLine {
    /// The text after the marker `///` or `//!`.
    pub text: Arc<str>,
    /// The span of the line including the marker.
    pub span: ir::Span,
}

/// Formats the text without the indentation that all lines have in common.
impl fmt::Display for Docs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lines = self.lines.iter().map(|line| line.text.trim_end());
        let indents = lines
            .clone()
            .filter(|line| !line.is_empty())
            .map(|line| line.len() - line.trim_start_matches(' ').len());
        let indent = indents.min().unwrap_or(0);
        for line in lines {
            writeln!(f, "{}", line.get(indent..).unwrap_or_default())?;
        }
        Ok(())
    }
}

fn fmt_path<'t>(
    f: &mut fmt::Formatter<'_>,
    is_absolute: bool,
    segments: impl IntoIterator<Item = &'t Identifier>,
) -> fmt::Result {
    let separators = iter::once(if is_absolute { "::" } else { "" }).chain(iter::repeat("::"));
    for (separator, segment) in separators.zip(segments) {
        write!(f, "{separator}{segment}")?;
    }
    Ok(())
}
