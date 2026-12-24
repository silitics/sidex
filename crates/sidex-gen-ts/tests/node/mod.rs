//! Compiles generated TypeScript code and runs it with Node.js.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use tempfile::TempDir;

/// Source code of the TypeScript packages, relative to the directory of this crate.
const PACKAGES: &str = "../../languages/typescript/packages";

/// Configuration of the TypeScript compiler, which is as strict as possible for users.
const TSCONFIG: &str = r#"{
  "compilerOptions": {
    "target": "es2020",
    "module": "commonjs",
    "lib": ["es2020", "dom"],
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "declaration": true,
    "composite": true,
    "rootDir": ".",
    "outDir": "./out"
  },
  "include": ["**/*.ts"]
}"#;

/// TypeScript project in a temporary directory.
///
/// The project contains the sources of `@sidex/types` in the directory `types` and those
/// of `@sidex/validate` in the directory `validate`.
pub struct Project {
    dir: TempDir,
    node: PathBuf,
    tsc: PathBuf,
}

impl Project {
    /// Creates a project, or returns [`None`] if the test should be skipped because a
    /// tool is not installed or the environment variable `SIDEX_SKIP_NODE_TESTS` is
    /// set.
    pub fn new() -> Option<Self> {
        if env::var_os("SIDEX_SKIP_NODE_TESTS").is_some() {
            return None;
        }
        let (Some(node), Some(tsc)) = (find_tool("node"), find_tool("tsc")) else {
            eprintln!("Skipped because `node` or `tsc` is not installed.");
            return None;
        };
        let dir = tempfile::tempdir().unwrap();
        for package in ["types", "validate"] {
            let target = dir.path().join(package);
            fs::create_dir(&target).unwrap();
            for entry in fs::read_dir(Path::new(PACKAGES).join(package).join("src")).unwrap() {
                let path = entry.unwrap().path();
                fs::copy(&path, target.join(path.file_name().unwrap())).unwrap();
            }
        }
        Some(Self { dir, node, tsc })
    }

    /// Adds generated files to the directory `name`.
    pub fn add(&self, name: &str, files: &BTreeMap<String, String>) {
        let dir = self.dir.path().join(name);
        fs::create_dir(&dir).unwrap();
        for (file, code) in files {
            let code = code
                .replace("@sidex/types", "../types/index")
                .replace("@sidex/validate", "../validate/index");
            fs::write(dir.join(file), code).unwrap();
        }
    }

    /// Compiles the project, runs the script `code`, and returns its output.
    pub fn run(&self, code: &str) -> String {
        let dir = self.dir.path();
        fs::write(dir.join("driver.ts"), code).unwrap();
        fs::write(dir.join("tsconfig.json"), TSCONFIG).unwrap();
        run(Command::new(&self.tsc).current_dir(dir));
        run(Command::new(&self.node).arg(dir.join("out/driver.js")))
    }
}

/// Runs a command, which must succeed, and returns its output.
fn run(command: &mut Command) -> String {
    let output = command.output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?}:\n{stdout}\n{stderr}");
    stdout
}

fn find_tool(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
}
