//! Name resolution.

use std::collections::BTreeMap;
use std::ptr;

use sidex_diagnostics::Diagnostic;
use sidex_ir as ir;
use sidex_ir::ImportTarget;
use sidex_syntax::ast;

use crate::program::Program;

/// The names that are visible in a schema.
pub(crate) struct Scope<'p> {
    program: &'p Program,
    bundle: ir::BundleIdx,
    names: BTreeMap<String, ImportTarget>,
}

/// A path that does not resolve.
#[derive(Debug)]
pub(crate) struct Unresolved {
    /// The index of the first segment that does not resolve.
    segment: usize,
    message: String,
    help: Option<String>,
}

impl<'p> Scope<'p> {
    /// Creates the scope of `schema` and reports its imports that do not resolve.
    ///
    /// If a name has multiple meanings, definitions of the schema have precedence over
    /// imports, earlier imports over later ones, and imports over built-in types.
    pub(crate) fn new(program: &'p Program, schema: ir::SchemaIdx) -> Self {
        let mut scope = Self {
            program,
            bundle: program[schema].bundle,
            names: BTreeMap::new(),
        };
        scope.insert_members(&ImportTarget::Schema(schema));
        for import in &program[schema].imports {
            scope.insert_import(import);
        }
        scope.insert_members(&ImportTarget::Schema(program.builtins()));
        scope
    }

    pub(crate) fn names(&self) -> &BTreeMap<String, ImportTarget> {
        &self.names
    }

    /// Resolves a path that is used in the schema.
    pub(crate) fn resolve(
        &self,
        is_absolute: bool,
        segments: &[&str],
    ) -> Result<ImportTarget, Unresolved> {
        if is_absolute {
            return self.resolve_members(None, segments);
        }
        let Some((first, rest)) = segments.split_first() else {
            panic!("paths should have at least one segment");
        };
        let Some(target) = self.names.get(*first) else {
            return Err(Unresolved {
                segment: 0,
                message: format!("Cannot find `{first}` in this schema."),
                help: Some("Define it in this schema or import it.".to_owned()),
            });
        };
        let resolved = self.resolve_members(Some(target.clone()), rest);
        resolved.map_err(|error| {
            Unresolved {
                segment: error.segment + 1,
                ..error
            }
        })
    }

    fn insert_import(&mut self, import: &ast::Import) {
        let mut last_unresolved = None;
        for path in import.paths() {
            let start = (!path.is_absolute).then_some(ImportTarget::Bundle(self.bundle));
            let segments = path.segments.iter().map(|segment| segment.as_str());
            let target = match self.resolve_members(start, &segments.collect::<Vec<_>>()) {
                Ok(target) => target,
                Err(error) => {
                    // Paths of the same group share segments.
                    let segment = path.segments[error.segment];
                    if !last_unresolved.is_some_and(|last| ptr::eq(last, segment)) {
                        error.report(segment);
                    }
                    last_unresolved = Some(segment);
                    continue;
                }
            };
            match (path.segments.last(), &target) {
                (Some(def), ImportTarget::Def(_)) if path.is_wildcard => {
                    Diagnostic::error("Definitions have no members to import with `*`.")
                        .with_labeled_span(Some(def.span.clone()), "this is a definition")
                        .emit();
                }
                (Some(name), _) if !path.is_wildcard => self.insert(name.as_str(), target),
                _ => self.insert_members(&target),
            }
        }
    }

    /// Inserts everything that a bundle or schema contains.
    fn insert_members(&mut self, target: &ImportTarget) {
        let program = self.program;
        match target {
            ImportTarget::Bundle(bundle) => {
                for (name, &schema) in &program[*bundle].schemas {
                    self.insert(name, ImportTarget::Schema(schema));
                }
            }
            ImportTarget::Schema(schema) => {
                // If there are multiple definitions with the same name, the last one wins.
                for &def in program[*schema].defs.iter().rev() {
                    let name = program.def(def).ast.name.as_str();
                    self.insert(name, ImportTarget::Def(program.def_ref(def)));
                }
            }
            ImportTarget::Def(_) => {}
        }
    }

    /// Inserts a name unless it already has a meaning.
    fn insert(&mut self, name: &str, target: ImportTarget) {
        self.names.entry(name.to_owned()).or_insert(target);
    }

    /// Resolves a path relative to `start`, or relative to the dependencies of the
    /// bundle if `start` is `None`.
    fn resolve_members(
        &self,
        start: Option<ImportTarget>,
        segments: &[&str],
    ) -> Result<ImportTarget, Unresolved> {
        let mut target = start;
        for (segment, name) in segments.iter().enumerate() {
            let member = self.member(target.as_ref(), name);
            target = Some(member.map_err(|(message, help)| {
                Unresolved {
                    segment,
                    message,
                    help,
                }
            })?);
        }
        Ok(target.expect("absolute paths should have at least one segment"))
    }

    /// Finds a member of `parent`, or a dependency if `parent` is `None`.
    ///
    /// An error consists of a message and a help message.
    fn member(
        &self,
        parent: Option<&ImportTarget>,
        name: &str,
    ) -> Result<ImportTarget, (String, Option<String>)> {
        let program = self.program;
        let dependencies = &program[self.bundle].dependencies;
        match parent {
            None => {
                let bundle = dependencies.get(name).copied();
                bundle.map(ImportTarget::Bundle).ok_or_else(|| {
                    let help = "Declare the bundle as a dependency in `sidex.toml`.";
                    (format!("Unknown bundle `{name}`."), Some(help.to_owned()))
                })
            }
            Some(&ImportTarget::Bundle(bundle)) => {
                let schema = program[bundle].schemas.get(name).copied();
                schema.map(ImportTarget::Schema).ok_or_else(|| {
                    let bundle_name = &program[bundle].manifest.metadata.name;
                    // Relative imports start in the bundle of the schema.
                    let is_dependency = bundle == self.bundle && dependencies.contains_key(name);
                    (
                        format!("Bundle `{bundle_name}` has no schema `{name}`."),
                        is_dependency
                            .then(|| format!("Import from the bundle `{name}` with `::{name}`.")),
                    )
                })
            }
            Some(&ImportTarget::Schema(schema)) => {
                let def = program.find_def(schema, name);
                def.map(ImportTarget::Def).ok_or_else(|| {
                    let schema_name = &program[schema].name;
                    let message = format!("Schema `{schema_name}` has no definition `{name}`.");
                    (message, None)
                })
            }
            Some(ImportTarget::Def(_)) => {
                let message = format!("Definitions have no members, so `{name}` does not exist.");
                Err((message, None))
            }
        }
    }
}

impl Unresolved {
    /// The index of the first segment that does not resolve.
    pub(crate) fn segment(&self) -> usize {
        self.segment
    }

    /// Reports the error at `segment`, which is the one that does not resolve.
    pub(crate) fn report(self, segment: &ast::Identifier) {
        let mut diagnostic = Diagnostic::error(self.message)
            .with_labeled_span(Some(segment.span.clone()), "not found");
        if let Some(help) = self.help {
            diagnostic = diagnostic.with_help(help);
        }
        diagnostic.emit();
    }
}
