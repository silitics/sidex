//! Lints for schemas.

use std::collections::HashSet;

use sidex_diagnostics::Diagnostic;
use sidex_ir as ir;
use sidex_syntax::ast;

use crate::program::Program;
use crate::program::Schema;

/// An import of a name that its schema does not use.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct UnusedImport {
    /// The schema.
    pub schema: ir::SchemaIdx,
    /// The name.
    pub name: String,
    /// The full path, such as `::bundle::schema::Name`.
    pub path: String,
    /// The span of the name.
    pub span: ir::Span,
}

impl UnusedImport {
    /// Reports the import as a warning.
    pub fn report(&self) {
        Diagnostic::warning(format!("Unused import `{}`.", self.name))
            .with_labeled_span(Some(self.span.clone()), "unused import")
            .with_help("Remove the import or run `sidex check --fix`.")
            .emit();
    }
}

/// Finds the unused imports of `bundle` in the order of the sources.
///
/// Imports with `*` are never unused. A name in an attribute counts as a use because
/// attributes can refer to types.
pub fn unused_imports(program: &Program, bundle: ir::BundleIdx) -> Vec<UnusedImport> {
    let mut unused = Vec::new();
    for &idx in program[bundle].schemas.values() {
        let schema = &program[idx];
        let used_names = used_names(program, schema);
        for path in schema.imports.iter().flat_map(ast::Import::paths) {
            if let Some(name) = path.segments.last()
                && !path.is_wildcard
                && !used_names.contains(name.as_str())
            {
                unused.push(UnusedImport {
                    schema: idx,
                    name: name.to_string(),
                    path: path.to_string(),
                    span: name.span.clone(),
                });
            }
        }
    }
    unused
}

/// The names that `schema` uses without the names of type variables.
fn used_names<'p>(program: &'p Program, schema: &'p Schema) -> HashSet<&'p str> {
    let mut names = HashSet::new();
    for attr in &schema.attrs {
        visit_attr_paths(attr, &mut |path| names.extend(first_name(path)));
    }
    for &def in &schema.defs {
        let def = &program.def(def).ast;
        let mut visit_type = |path: &'p ast::Path| {
            if let Some(name) = first_name(path)
                && !(path.segments.len() == 1 && def.vars.iter().any(|var| var.as_str() == name))
            {
                names.insert(name);
            }
        };
        let mut attrs = def.attrs.iter().collect::<Vec<_>>();
        match &def.kind {
            ast::DefKind::Alias(typ) | ast::DefKind::Wrapper(typ) => {
                typ.visit_paths(&mut visit_type);
            }
            ast::DefKind::Opaque => {}
            ast::DefKind::Record(fields) => {
                for field in fields {
                    field.typ.visit_paths(&mut visit_type);
                    attrs.extend(&field.attrs);
                }
            }
            ast::DefKind::Variant(cases) => {
                for case in cases {
                    attrs.extend(&case.attrs);
                    if let Some(typ) = &case.typ {
                        typ.visit_paths(&mut visit_type);
                    }
                }
            }
        }
        for attr in attrs {
            visit_attr_paths(attr, &mut |path| names.extend(first_name(path)));
        }
    }
    names
}

/// The first segment of a path unless the path is absolute.
fn first_name(path: &ast::Path) -> Option<&str> {
    let first = path.segments.first().filter(|_| !path.is_absolute)?;
    Some(first.as_str())
}

/// Calls `visit` with the paths that are values of `attr`.
fn visit_attr_paths<'t>(attr: &'t ast::Attr, visit: &mut impl FnMut(&'t ast::Path)) {
    match &attr.kind {
        ast::AttrKind::Path(path) => visit(path),
        ast::AttrKind::List { args, .. } => {
            for arg in args {
                visit_attr_paths(arg, visit);
            }
        }
        ast::AttrKind::Assign { value, .. } => visit_attr_paths(value, visit),
        ast::AttrKind::Tokens(_) => {}
    }
}
