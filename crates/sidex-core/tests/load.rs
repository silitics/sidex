//! Tests for loading bundles from the filesystem.

use std::fs;
use std::path::Path;

use sidex_core::Program;
use sidex_core::bundle::LoadError;
use sidex_core::diagnostics::DiagnosticCtx;
use tempfile::TempDir;

/// The paths of dependencies are relative to the bundle that depends on them, and the
/// names in the manifest are independent of the names of the bundles.
#[test]
fn transitive_dependencies() {
    let dir = tempfile::tempdir().unwrap();
    write_bundle(
        &dir.path().join("app"),
        "app",
        &[("types", "../libs/types")],
        "import ::types::main::Middle record App { middle: Middle }",
    );
    write_bundle(
        &dir.path().join("libs/types"),
        "app_types",
        &[("base", "../base")],
        "record Middle { base: ::base::main::Base }",
    );
    write_bundle(&dir.path().join("libs/base"), "base", &[], "record Base {}");
    let compiled = sidex_testing::compile_dir(dir.path().join("app"));
    let names = ["App", "Middle", "Base"].map(|name| compiled.def(name).name.as_str().to_owned());
    assert_eq!(names, ["App", "Middle", "Base"]);
}

/// Bundles can depend on each other.
#[test]
fn cyclic_dependencies() {
    let dir = tempfile::tempdir().unwrap();
    for (name, other) in [("a", "b"), ("b", "a")] {
        write_bundle(
            &dir.path().join(name),
            name,
            &[(other, &format!("../{other}"))],
            &format!("record In_{name} {{ other?: ::{other}::main::In_{other} }}"),
        );
    }
    let compiled = sidex_testing::compile_dir(dir.path().join("a"));
    assert_eq!(compiled.ir.user_defs().count(), 2);
}

/// Bundle names are unique, and only the original bundles can use the names of the
/// bundles that are part of the compiler.
#[test]
fn conflicting_names() {
    let dir = bundle("demo", &[("other", "other")]);
    write_bundle(&dir.path().join("other"), "demo", &[], "");
    assert!(matches!(
        load(dir.path()),
        LoadError::DuplicateName { name, .. } if name == "demo"
    ));

    let dir = bundle("core", &[]);
    assert!(matches!(
        load(dir.path()),
        LoadError::ReservedName { name, .. } if name == "core"
    ));

    sidex_testing::compile_dir("lib/core");
}

/// The names of the bundles that are part of the compiler are reserved.
#[test]
fn reserved_dependency() {
    let dir = bundle("demo", &[("core", "other")]);
    write_bundle(&dir.path().join("other"), "other", &[], "");
    assert!(matches!(
        load(dir.path()),
        LoadError::ReservedDependency { name, .. } if name == "core"
    ));
}

/// Schemas can be symbolic links.
#[cfg(unix)]
#[test]
fn linked_schemas() {
    let dir = bundle("demo", &[]);
    let shared = dir.path().join("shared.txt");
    fs::write(&shared, "record Shared {}").unwrap();
    std::os::unix::fs::symlink(shared, dir.path().join("schemas/shared.sidex")).unwrap();
    sidex_testing::compile_dir(dir.path()).def("Shared");
}

/// Names that schemas cannot import are errors.
#[test]
fn invalid_names() {
    for name in ["", "my-models", "a/b", "2d", "true"] {
        let error = load(bundle(name, &[]).path());
        assert!(matches!(error, LoadError::InvalidName { .. }), "{name}");
    }
    let dir = bundle("demo", &[]);
    fs::write(dir.path().join("schemas/main copy.sidex"), "").unwrap();
    assert!(matches!(
        load(dir.path()),
        LoadError::InvalidName { name, .. } if name == "main copy"
    ));
}

/// Errors distinguish missing files from invalid manifests.
#[test]
fn unusable_bundles() {
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(load(dir.path()), LoadError::Read { .. }));
    fs::write(dir.path().join("sidex.toml"), "bundle = 1").unwrap();
    assert!(matches!(load(dir.path()), LoadError::Manifest { .. }));
}

/// The intermediate representation does not depend on the seeds of hash maps, which
/// differ between the maps of a process.
#[test]
fn compilation_is_deterministic() {
    let compile = || {
        let compiled = sidex_testing::compile_dir("../../tests/json");
        sidex::formats::json::to_string(&compiled.ir).unwrap()
    };
    assert_eq!(compile(), compile());
}

/// Creates a bundle with an empty schema.
fn bundle(name: &str, dependencies: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    write_bundle(dir.path(), name, dependencies, "");
    dir
}

fn write_bundle(dir: &Path, name: &str, dependencies: &[(&str, &str)], schema: &str) {
    let mut manifest =
        format!("[bundle]\nname = \"{name}\"\nversion = \"0.1.0\"\n[dependencies]\n");
    for (name, path) in dependencies {
        manifest += &format!("{name} = {{ path = \"{path}\" }}\n");
    }
    fs::create_dir_all(dir.join("schemas")).unwrap();
    fs::write(dir.join("sidex.toml"), manifest).unwrap();
    fs::write(dir.join("schemas/main.sidex"), schema).unwrap();
}

/// Returns the error of loading the bundle in the directory `dir`.
fn load(dir: &Path) -> LoadError {
    DiagnosticCtx::new()
        .exec(|| Program::new().load_bundle(dir))
        .unwrap_err()
}
