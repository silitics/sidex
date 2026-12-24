//! Bundles in the filesystem.
//!
//! A bundle is a directory with a [manifest](Manifest) and a directory of schemas:
//!
//! ```text
//! <bundle>/
//!     sidex.toml
//!     schemas/
//!         <schema>.sidex
//! ```

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use serde::Deserialize;
use serde::Serialize;
use sidex_ir as ir;
use thiserror::Error;

/// The name of the manifest file.
pub const MANIFEST_NAME: &str = "sidex.toml";
/// The name of the directory with the schemas.
pub const SCHEMAS_DIR: &str = "schemas";
/// The extension of schema files.
const SCHEMA_EXTENSION: &str = "sidex";

/// The manifest of a bundle.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Manifest {
    /// The metadata of the bundle.
    #[serde(rename = "bundle", with = "sidex::serde")]
    pub metadata: ir::Metadata,
    /// The bundles that the schemas can import from, keyed by the name to import from.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dependencies: BTreeMap<String, Dependency>,
    /// The groups that the bundle declares, keyed by name.
    #[serde(
        default,
        with = "sidex::serde",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub groups: BTreeMap<String, ir::Group>,
    /// The configurations of the generators, keyed by backend.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub backend: BTreeMap<String, serde_json::Value>,
}

impl Manifest {
    /// Creates a manifest without dependencies, groups, and configurations.
    pub fn new(metadata: ir::Metadata) -> Self {
        Self {
            metadata,
            dependencies: BTreeMap::new(),
            groups: BTreeMap::new(),
            backend: BTreeMap::new(),
        }
    }

    /// Loads the manifest of the bundle in the directory `bundle_path`.
    pub fn load(bundle_path: &Path) -> Result<Self, LoadError> {
        let path = bundle_path.join(MANIFEST_NAME);
        let text = read_to_string(&path)?;
        toml::from_str(&text).map_err(|source| LoadError::Manifest { path, source })
    }
}

/// A dependency of a bundle.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Dependency {
    /// The path of the bundle relative to the bundle with the dependency.
    pub path: PathBuf,
}

/// Error when loading a bundle.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LoadError {
    /// A file or directory cannot be read.
    #[error("cannot read `{}`", path.display())]
    Read {
        /// The file or directory.
        path: PathBuf,
        /// The reason.
        source: io::Error,
    },
    /// A manifest is invalid.
    #[error("invalid manifest `{}`", path.display())]
    Manifest {
        /// The manifest.
        path: PathBuf,
        /// The reason.
        source: toml::de::Error,
    },
    /// The name of a bundle or schema is not an identifier, so nothing can import it.
    #[error("the name `{name}` of `{}` is not an identifier", path.display())]
    InvalidName {
        /// The name.
        name: String,
        /// The bundle or schema.
        path: PathBuf,
    },
    /// Two bundles have the same name.
    #[error(
        "the bundles `{}` and `{}` have the same name `{name}`",
        path.display(),
        other_path.display()
    )]
    DuplicateName {
        /// The name.
        name: String,
        /// The bundle that was loaded last.
        path: PathBuf,
        /// The bundle that was loaded first.
        other_path: PathBuf,
    },
    /// A dependency has the name of a bundle that is part of the compiler.
    #[error("the dependency `{name}` of `{}` has a reserved name", path.display())]
    ReservedDependency {
        /// The name in the manifest.
        name: String,
        /// The bundle with the dependency.
        path: PathBuf,
    },
    /// A bundle has the name of a bundle that is part of the compiler.
    #[error("the bundle `{}` has the reserved name `{name}`", path.display())]
    ReservedName {
        /// The name.
        name: String,
        /// The bundle.
        path: PathBuf,
    },
}

/// Finds the bundle that contains `path`, which is `path` itself or one of its parents.
pub fn locate_bundle(path: &Path) -> Result<Option<PathBuf>, LoadError> {
    let path = canonicalize(path)?;
    let bundle_path = path
        .ancestors()
        .find(|ancestor| ancestor.join(MANIFEST_NAME).is_file());
    Ok(bundle_path.map(Path::to_owned))
}

/// Returns the sorted paths of the schemas of the bundle in the directory `bundle_path`.
pub fn schema_paths(bundle_path: &Path) -> Result<Vec<PathBuf>, LoadError> {
    let dir = bundle_path.join(SCHEMAS_DIR);
    let paths = fs::read_dir(&dir).and_then(|entries| {
        let mut paths = Vec::new();
        for entry in entries {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == SCHEMA_EXTENSION) && path.is_file() {
                paths.push(path);
            }
        }
        // The order of directory entries depends on the filesystem.
        paths.sort_by(|a: &PathBuf, b| a.file_stem().cmp(&b.file_stem()));
        Ok(paths)
    });
    paths.map_err(|source| LoadError::Read { path: dir, source })
}

/// Checks the name of the bundle or schema at `path`.
pub(crate) fn check_name(name: &str, path: &Path) -> Result<(), LoadError> {
    if sidex_syntax::is_identifier(name) {
        return Ok(());
    }
    Err(LoadError::InvalidName {
        name: name.to_owned(),
        path: path.to_owned(),
    })
}

pub(crate) fn canonicalize(path: &Path) -> Result<PathBuf, LoadError> {
    path.canonicalize().map_err(|source| {
        LoadError::Read {
            path: path.to_owned(),
            source,
        }
    })
}

pub(crate) fn read_to_string(path: &Path) -> Result<String, LoadError> {
    fs::read_to_string(path).map_err(|source| {
        LoadError::Read {
            path: path.to_owned(),
            source,
        }
    })
}
