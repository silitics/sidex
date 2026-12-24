//! The command `generate`.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use clap::ValueEnum;
use eyre::OptionExt;
use eyre::Result;
use eyre::WrapErr;
use serde_json::Value;
use sidex_gen::Generator;
use sidex_gen::Job;
use sidex_gen_ir::IrGenerator;
use sidex_gen_json_schema::JsonSchemaGenerator;
use sidex_gen_py::PyGenerator;
use sidex_gen_rs::RustGenerator;
use sidex_gen_rs_embedded::EmbeddedRustGenerator;
use sidex_gen_ts::TsGenerator;

use crate::compile::compile_bundle;

#[derive(Debug, Parser)]
pub(crate) struct GenerateArgs {
    /// Backend that generates the code.
    #[clap(value_enum)]
    backend: Backend,
    /// Directory for the generated code.
    output: PathBuf,
    /// Override a backend-config field without editing `sidex.toml`.
    ///
    /// Format: `key.path=value`, repeatable. The `key.path` is a dot-separated
    /// JSON path into the backend's configuration object; `value` is parsed as
    /// JSON when possible, otherwise treated as a string. Example:
    ///
    ///   `--config-override opaque_lowering=json`
    ///
    /// Paths use `\.` to escape dots inside a key segment.
    #[clap(long = "config-override", value_name = "KEY=VALUE")]
    config_overrides: Vec<String>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Backend {
    Rust,
    RustEmbedded,
    Ts,
    Py,
    JsonSchema,
    Ir,
}

impl Backend {
    /// The name in the arguments and in the manifest.
    fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::RustEmbedded => "rust-embedded",
            Self::Ts => "ts",
            Self::Py => "py",
            Self::JsonSchema => "json-schema",
            Self::Ir => "ir",
        }
    }

    fn generator(self) -> Box<dyn Generator> {
        match self {
            Self::Rust => Box::new(RustGenerator::new()),
            Self::RustEmbedded => Box::new(EmbeddedRustGenerator),
            Self::Ts => Box::new(TsGenerator::new()),
            Self::Py => Box::new(PyGenerator::new()),
            Self::JsonSchema => Box::new(JsonSchemaGenerator),
            Self::Ir => Box::new(IrGenerator),
        }
    }
}

pub(crate) fn run(args: &GenerateArgs) -> Result<ExitCode> {
    let compiled = compile_bundle(None)?;
    let manifest = &compiled.program[compiled.bundle].manifest;
    let config = manifest.backend.get(args.backend.name());
    let mut config = config.cloned().unwrap_or_default();
    for config_override in &args.config_overrides {
        apply_override(&mut config, config_override)?;
    }

    fs::create_dir_all(&args.output)
        .wrap_err_with(|| format!("cannot create `{}`", args.output.display()))?;
    let job = Job {
        unit: &compiled.ir,
        bundle: compiled.bundle,
        output: &args.output,
        config: &config,
    };
    compiled.run(|| args.backend.generator().generate(job))?;
    Ok(ExitCode::SUCCESS)
}

/// Applies an override `key.path=value` to `config`.
///
/// Creates the tables on the path that do not exist.
fn apply_override(config: &mut Value, config_override: &str) -> Result<()> {
    let (path, value) = config_override.split_once('=').ok_or_eyre(format!(
        "--config-override `{config_override}` must be `key=value`"
    ))?;
    let value = serde_json::from_str(value).unwrap_or_else(|_| Value::from(value));
    let mut target = config;
    for key in split_path(path) {
        if !target.is_object() {
            *target = Value::Object(serde_json::Map::new());
        }
        target = &mut target[key];
    }
    *target = value;
    Ok(())
}

/// Splits `path` at dots, except for escaped ones.
fn split_path(path: &str) -> Vec<String> {
    let mut keys = vec![String::new()];
    let mut chars = path.chars();
    while let Some(c) = chars.next() {
        match c {
            '.' => keys.push(String::new()),
            _ => {
                let key = keys.last_mut().expect("there should be a current key");
                key.extend(if c == '\\' { chars.next() } else { Some(c) });
            }
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names of the backends are the same in the arguments and in the manifest.
    #[test]
    fn backend_names() {
        for backend in Backend::value_variants() {
            let value = backend.to_possible_value().unwrap();
            assert_eq!(value.get_name(), backend.name());
        }
    }

    /// Overrides create missing tables, replace existing values, and support escaped
    /// dots.
    #[test]
    fn overrides() {
        let mut config = Value::Null;
        for config_override in ["a.b=1", r"a.c\.d=text", r#"a.b=["x"]"#, "e=true"] {
            apply_override(&mut config, config_override).unwrap();
        }
        assert_eq!(
            config.to_string(),
            r#"{"a":{"b":["x"],"c.d":"text"},"e":true}"#
        );
        assert!(apply_override(&mut config, "a").is_err());
    }
}
