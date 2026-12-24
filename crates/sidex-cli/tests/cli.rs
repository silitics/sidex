//! Tests that run the command line tool.

use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::process::Stdio;

use tempfile::TempDir;

/// The command `new` creates a bundle that is ready to use and never replaces one.
#[test]
fn new() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(sidex(dir.path(), &["new", "demo"]), (0, String::new()));
    let demo = dir.path().join("demo");
    assert_eq!(sidex(&demo, &["check"]), (0, "✅ Looks good!\n".to_owned()));

    assert_eq!(
        sidex(dir.path(), &["new", "demo"]),
        (1, "error: `demo/sidex.toml` already exists\n".to_owned())
    );
    assert_eq!(
        sidex(dir.path(), &["new", "my-demo"]),
        (
            1,
            "error: the name `my-demo` is not an identifier\n".to_owned()
        )
    );
}

/// Errors in schemas have a location, and errors of commands name the cause.
#[test]
fn errors() {
    let dir = bundle("record Demo { a: Missing }");
    let (code, output) = sidex(dir.path(), &["check"]);
    assert_eq!(code, 1);
    assert!(output.contains("main.sidex:1:18"), "{output}");

    fs::remove_file(dir.path().join("sidex.toml")).unwrap();
    let (code, output) = sidex(dir.path(), &["check"]);
    assert_eq!(code, 1);
    assert!(output.starts_with("error: cannot find `sidex.toml` in"));

    let (code, output) = sidex(dir.path(), &["validate-ir", "ir.json"]);
    assert_eq!(code, 1);
    assert!(output.starts_with("error: cannot read `ir.json`: "));
    assert_eq!(sidex(dir.path(), &["generate", "cobol", "out"]).0, 2);
}

/// The command `check` also checks attributes that only plugins understand.
#[test]
fn check_plugins() {
    let dir = bundle(
        "record Demo {
            #[validate({ _ <= })] a: u8,
            #[deprecated(note = \"Unused.\", remove_in = \"0.1.0\")] b: u8,
        }",
    );
    let (_, output) = sidex(dir.path(), &["check"]);
    assert!(output.contains("Invalid `#[validate]` rule"), "{output}");
    assert!(output.contains("was scheduled to be removed"), "{output}");
}

/// The option `--fix` of `check` removes the unused imports.
#[test]
fn check_fix() {
    let dir = bundle("import a::A\nimport a::B\n\nalias Demo: A\n");
    fs::write(dir.path().join("schemas/a.sidex"), "opaque A\nopaque B\n").unwrap();
    let (code, output) = sidex(dir.path(), &["check"]);
    assert_eq!(code, 0);
    assert!(output.contains("Unused import `B`"), "{output}");

    assert_eq!(sidex(dir.path(), &["check", "--fix"]).0, 0);
    let text = fs::read_to_string(dir.path().join("schemas/main.sidex")).unwrap();
    assert_eq!(text, "import a::A\n\nalias Demo: A\n");
    assert_eq!(
        sidex(dir.path(), &["check"]),
        (0, "✅ Looks good!\n".to_owned())
    );
}

/// The exit code of `fmt --check` distinguishes unformatted schemas and syntax errors.
#[test]
fn fmt() {
    let dir = bundle("record Demo{a:u8}");
    let path = dir.path().join("schemas/main.sidex");
    assert_eq!(sidex(dir.path(), &["fmt", "--check"]).0, 1);
    assert_eq!(fs::read_to_string(&path).unwrap(), "record Demo{a:u8}");

    assert_eq!(sidex(dir.path(), &["fmt"]).0, 0);
    let formatted = "record Demo {\n    a: u8,\n}\n";
    assert_eq!(fs::read_to_string(&path).unwrap(), formatted);
    assert_eq!(sidex(dir.path(), &["fmt", "--check"]).0, 0);

    fs::write(&path, "record Demo {").unwrap();
    let (code, output) = sidex(dir.path(), &["fmt"]);
    assert_eq!(code, 2);
    assert!(output.contains("main.sidex:1:"), "{output}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "record Demo {");
}

/// The command `validate-ir` accepts what the backend `ir` generates.
#[test]
fn intermediate_representation() {
    let dir = bundle("record Demo { a: u8 }");
    assert_eq!(sidex(dir.path(), &["generate", "ir", "out"]).0, 0);
    assert_eq!(sidex(dir.path(), &["validate-ir", "out/ir.json"]).0, 0);
}

/// Readers may close the output early, as `head` does.
#[test]
fn closed_output() {
    let dir = bundle("record Demo { a: string }");
    let mut child = command(dir.path())
        .args(["json", "generate", "demo::main::Demo", "--count", "100000"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    stdout.read_exact(&mut [0]).unwrap();
    drop(stdout);
    let output = child.wait_with_output().unwrap();
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "");
    assert!(output.status.success());
}

/// Creates a bundle `demo` with a schema `main`.
fn bundle(schema: &str) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let manifest = "[bundle]\nname = \"demo\"\nversion = \"0.1.0\"\n";
    fs::write(dir.path().join("sidex.toml"), manifest).unwrap();
    fs::create_dir(dir.path().join("schemas")).unwrap();
    fs::write(dir.path().join("schemas/main.sidex"), schema).unwrap();
    dir
}

/// Runs the tool in the directory `dir` and returns its exit code and output.
fn sidex(dir: &Path, args: &[&str]) -> (i32, String) {
    let output = command(dir).args(args).output().unwrap();
    let text = String::from_utf8([output.stdout, output.stderr].concat()).unwrap();
    (output.status.code().unwrap(), text)
}

fn command(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_sidex"));
    command.current_dir(dir);
    command
}
