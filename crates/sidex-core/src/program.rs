//! Parsed bundles and their dependencies.

use std::collections::BTreeMap;
use std::ops::Index;
use std::path::Path;
use std::path::PathBuf;

use sidex_ir as ir;
use sidex_syntax::ast;

use crate::attrs;
use crate::builtins::BUILTIN_BUNDLES;
use crate::builtins::STD_BUNDLE_NAME;
use crate::bundle;
use crate::bundle::LoadError;
use crate::bundle::Manifest;
use crate::cycles;
use crate::lower;
use crate::type_params;

/// A set of parsed bundles, which includes all their dependencies.
///
/// The indices of bundles, schemas, definitions, and sources are the same as in the
/// intermediate representation of the program.
#[derive(Clone, Debug)]
pub struct Program {
    sources: Vec<ir::Source>,
    bundles: Vec<Bundle>,
    schemas: Vec<Schema>,
    defs: Vec<Def>,
}

/// A bundle of a [`Program`].
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Bundle {
    /// The manifest.
    pub manifest: Manifest,
    /// The directory of the bundle, unless the bundle was not loaded from the filesystem.
    pub path: Option<PathBuf>,
    /// Whether the bundle is only part of the program because it is part of the compiler.
    pub(crate) is_internal: bool,
    /// The bundles that schemas can import from, keyed by the name to import from.
    pub(crate) dependencies: BTreeMap<String, ir::BundleIdx>,
    /// The schemas, keyed by name.
    pub(crate) schemas: BTreeMap<String, ir::SchemaIdx>,
}

/// A schema of a [`Program`].
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Schema {
    /// The name.
    pub name: String,
    /// The source.
    pub source: ir::SourceIdx,
    pub(crate) bundle: ir::BundleIdx,
    pub(crate) docs: ast::Docs,
    pub(crate) attrs: Vec<ast::Attr>,
    pub(crate) imports: Vec<ast::Import>,
    /// The definitions in the order of the source.
    pub(crate) defs: Vec<ir::DefIdx>,
}

/// The text of a schema.
struct SchemaSource {
    name: String,
    text: String,
    path: Option<PathBuf>,
}

/// A definition of a [`Program`].
#[derive(Clone, Debug)]
pub(crate) struct Def {
    pub(crate) schema: ir::SchemaIdx,
    pub(crate) ast: ast::Def,
}

impl Program {
    /// Creates a program with the bundles that are part of the compiler.
    pub fn new() -> Self {
        let mut program = Self {
            sources: Vec::new(),
            bundles: Vec::new(),
            schemas: Vec::new(),
            defs: Vec::new(),
        };
        for builtin in BUILTIN_BUNDLES {
            let manifest = toml::from_str(builtin.manifest)
                .expect("manifests of built-in bundles should be valid");
            let bundle = program.insert_bundle(manifest, builtin.schemas);
            program.bundles[bundle.idx()].is_internal = true;
        }
        program
    }

    /// Adds a bundle that is not in the filesystem.
    ///
    /// The `schemas` are pairs of a name and a text. The dependencies in the `manifest`
    /// have no effect because they are relative to the directory of the bundle.
    ///
    /// # Panics
    ///
    /// Panics if there is no active diagnostic context and a schema has a syntax error.
    pub fn insert_bundle(&mut self, manifest: Manifest, schemas: &[(&str, &str)]) -> ir::BundleIdx {
        let sources = schemas.iter().map(|&(name, text)| {
            SchemaSource {
                name: name.to_owned(),
                text: text.to_owned(),
                path: None,
            }
        });
        self.push_bundle(manifest, None, sources)
    }

    /// Loads the bundle in the directory `path` together with its dependencies.
    ///
    /// The program is incomplete after an error, so create a new one to try again.
    ///
    /// # Panics
    ///
    /// Panics if there is no active diagnostic context and a schema has a syntax error.
    pub fn load_bundle(&mut self, path: &Path) -> Result<ir::BundleIdx, LoadError> {
        let known = self.bundles.len();
        let root = self.load_without_dependencies(path)?;
        let mut pending = Vec::from_iter((root.idx() >= known).then_some(root));
        while let Some(bundle) = pending.pop() {
            let Bundle { manifest, path, .. } = self[bundle].clone();
            let path = path.expect("the bundle should be loaded from the filesystem");
            for (name, dependency) in manifest.dependencies {
                let known = self.bundles.len();
                let dependency = self.load_without_dependencies(&path.join(dependency.path))?;
                if dependency.idx() >= known {
                    pending.push(dependency);
                }
                let dependencies = &mut self.bundles[bundle.idx()].dependencies;
                // Every bundle depends on the ones that are part of the compiler.
                if *dependencies.entry(name.clone()).or_insert(dependency) != dependency {
                    return Err(LoadError::ReservedDependency { name, path });
                }
            }
        }
        Ok(root)
    }

    /// Compiles the program to the intermediate representation.
    ///
    /// Generators generate code for the bundle `root`. Errors are reported as
    /// diagnostics. The result is incomplete if there are any.
    ///
    /// # Panics
    ///
    /// Panics if there is no active diagnostic context and the program has an error.
    pub fn compile(&self, root: ir::BundleIdx) -> ir::Ir {
        let (mut ir, scopes) = lower::lower(self, root);
        cycles::break_cycles(&mut ir, &lower::placeholder(self));
        let is_finite = type_params::check(&ir);
        attrs::parse_attrs(&mut ir, &scopes);
        let instances = if is_finite {
            ir.instances()
        } else {
            Vec::new()
        };
        sidex_attrs_json::check(&ir, &instances);
        sidex_attrs_api::assign_groups(&mut ir);
        ir
    }

    /// The sources of all schemas, which diagnostics refer to.
    pub fn sources(&self) -> &[ir::Source] {
        &self.sources
    }

    /// The bundles, starting with the ones that are part of the compiler.
    pub fn bundles(&self) -> &[Bundle] {
        &self.bundles
    }

    pub(crate) fn schemas(&self) -> &[Schema] {
        &self.schemas
    }

    pub(crate) fn def(&self, def: ir::DefIdx) -> &Def {
        &self.defs[def.idx()]
    }

    /// A reference to the definition with index `def`.
    pub(crate) fn def_ref(&self, def: ir::DefIdx) -> ir::DefRef {
        let schema = self.def(def).schema;
        ir::DefRef::new(self[schema].bundle, schema, def)
    }

    /// The schema of the standard library with the built-in types.
    pub(crate) fn builtins(&self) -> ir::SchemaIdx {
        self[ir::STD_BUNDLE_IDX].schemas["builtins"]
    }

    /// Finds the definition called `name` in `schema`.
    ///
    /// This is the first one if there are multiple, which is an error.
    pub(crate) fn find_def(&self, schema: ir::SchemaIdx, name: &str) -> Option<ir::DefRef> {
        let mut defs = self[schema].defs.iter().copied();
        let def = defs.find(|&def| self.def(def).ast.name.as_str() == name)?;
        Some(self.def_ref(def))
    }

    fn load_without_dependencies(&mut self, path: &Path) -> Result<ir::BundleIdx, LoadError> {
        let path = bundle::canonicalize(path)?;
        let mut bundles = self.bundles.iter();
        if let Some(idx) = bundles.position(|bundle| bundle.path.as_ref() == Some(&path)) {
            return Ok(ir::BundleIdx::from(idx));
        }

        let manifest = Manifest::load(&path)?;
        bundle::check_name(&manifest.metadata.name, &path)?;
        let mut sources = Vec::new();
        for path in bundle::schema_paths(&path)? {
            let name = path.file_stem().expect("schemas should have a file name");
            let name = name.to_string_lossy().into_owned();
            bundle::check_name(&name, &path)?;
            sources.push(SchemaSource {
                name,
                text: bundle::read_to_string(&path)?,
                path: Some(path),
            });
        }

        let name = &manifest.metadata.name;
        let mut bundles = self.bundles.iter();
        let Some(idx) = bundles.position(|bundle| bundle.manifest.metadata.name == *name) else {
            return Ok(self.push_bundle(manifest, Some(path), sources));
        };
        let name = name.clone();
        if let Some(other_path) = self.bundles[idx].path.clone() {
            return Err(LoadError::DuplicateName {
                name,
                path,
                other_path,
            });
        }
        if !self.has_schemas(idx.into(), &sources) {
            return Err(LoadError::ReservedName { name, path });
        }
        // The user compiles the source of a bundle that is part of the compiler.
        self.bundles[idx].path = Some(path);
        self.bundles[idx].is_internal = false;
        Ok(ir::BundleIdx::from(idx))
    }

    /// Whether the schemas of `bundle` are the same as `sources`.
    fn has_schemas(&self, bundle: ir::BundleIdx, sources: &[SchemaSource]) -> bool {
        let schemas = self[bundle].schemas.iter().map(|(name, &schema)| {
            let source = &self.sources[self[schema].source.idx()];
            (name.as_str(), source.text.as_deref())
        });
        let sources = sources
            .iter()
            .map(|source| (source.name.as_str(), Some(source.text.as_str())));
        schemas.eq(sources)
    }

    /// Parses the schemas of a bundle and adds the bundle.
    fn push_bundle(
        &mut self,
        manifest: Manifest,
        path: Option<PathBuf>,
        sources: impl IntoIterator<Item = SchemaSource>,
    ) -> ir::BundleIdx {
        let bundle = ir::BundleIdx::from(self.bundles.len());
        let mut schemas = BTreeMap::new();
        for source in sources {
            let schema = self.push_schema(bundle, &source);
            schemas.insert(source.name, schema);
        }
        self.bundles.push(Bundle {
            manifest,
            path,
            is_internal: false,
            dependencies: BTreeMap::from([(STD_BUNDLE_NAME.to_owned(), ir::STD_BUNDLE_IDX)]),
            schemas,
        });
        bundle
    }

    fn push_schema(&mut self, bundle: ir::BundleIdx, source: &SchemaSource) -> ir::SchemaIdx {
        let source_idx = ir::SourceIdx::from(self.sources.len());
        let path = source.path.as_ref();
        self.sources.push(
            ir::Source::new()
                .with_text(Some(source.text.clone()))
                .with_origin(path.map(|path| path.to_string_lossy().into_owned())),
        );

        let ast::Schema {
            docs, attrs, items, ..
        } = sidex_syntax::parse(source_idx, &source.text).schema;
        let schema = ir::SchemaIdx::from(self.schemas.len());
        let mut imports = Vec::new();
        let mut defs = Vec::new();
        for item in items {
            match item {
                ast::Item::Import(import) => imports.push(import),
                ast::Item::Def(ast) => {
                    defs.push(ir::DefIdx::from(self.defs.len()));
                    self.defs.push(Def { schema, ast });
                }
            }
        }
        self.schemas.push(Schema {
            name: source.name.clone(),
            source: source_idx,
            bundle,
            docs,
            attrs,
            imports,
            defs,
        });
        schema
    }
}

impl Default for Program {
    fn default() -> Self {
        Self::new()
    }
}

impl Index<ir::BundleIdx> for Program {
    type Output = Bundle;

    fn index(&self, idx: ir::BundleIdx) -> &Self::Output {
        &self.bundles[idx.idx()]
    }
}

impl Index<ir::SchemaIdx> for Program {
    type Output = Schema;

    fn index(&self, idx: ir::SchemaIdx) -> &Self::Output {
        &self.schemas[idx.idx()]
    }
}
