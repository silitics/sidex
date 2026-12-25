//! Determines the version that `sidex --version` shows.

use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=SIDEX_GIT_VERSION");
    println!("cargo:rerun-if-changed=build.rs");

    // Without its own repository, for example in a source archive, the crate may be part
    // of an unrelated one.
    let has_repository = Path::new("../../.git").exists();
    if has_repository {
        println!("cargo:rerun-if-changed=../../.git/HEAD");
        println!("cargo:rerun-if-changed=../../.git/refs");
    }

    let version = std::env::var("SIDEX_GIT_VERSION")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| has_repository.then(git_describe).flatten())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());

    println!("cargo:rustc-env=SIDEX_GIT_VERSION={version}");
}

/// Describes the current commit relative to the last release.
fn git_describe() -> Option<String> {
    let output = Command::new("git")
        .args(["describe", "--tags", "--always", "--dirty"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!version.is_empty()).then_some(version)
}
