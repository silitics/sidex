//! The commands `json …`.

use std::io;
use std::io::Write;
use std::process::ExitCode;

use clap::Parser;
use clap::Subcommand;
use eyre::OptionExt;
use eyre::Result;
use rand::RngCore;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use sidex_fuzz::Config;
use sidex_fuzz::Source;

use crate::compile::compile_bundle;

#[derive(Debug, Parser)]
pub(crate) struct JsonArgs {
    #[clap(subcommand)]
    command: JsonCommand,
}

#[derive(Debug, Subcommand)]
enum JsonCommand {
    /// Generate random JSON instances conforming to a Sidex type.
    Generate(GenerateArgs),
}

#[derive(Debug, Parser)]
struct GenerateArgs {
    /// Fully qualified type to generate, in the form `bundle::schema::Name`.
    type_path: String,
    /// Number of samples to emit (one JSON value per line).
    #[clap(long, default_value_t = 1)]
    count: usize,
    /// Seed for the PRNG. Random by default; pass an explicit value for
    /// reproducible output.
    #[clap(long)]
    seed: Option<u64>,
    /// Pretty-print each JSON sample on its own.
    ///
    /// Without this flag samples are emitted as compact JSON, one per line, so
    /// the output is line-addressable for piping into round-trip harnesses.
    #[clap(long)]
    pretty: bool,
    /// Maximum recursion depth for nested types.
    #[clap(long)]
    max_depth: Option<usize>,
    /// Maximum length of generated lists, maps, and free-form objects.
    #[clap(long)]
    max_collection_len: Option<usize>,
    /// Maximum length of generated strings and free-form object keys.
    #[clap(long)]
    max_string_len: Option<usize>,
}

pub(crate) fn run(args: &JsonArgs) -> Result<ExitCode> {
    match &args.command {
        JsonCommand::Generate(args) => generate(args),
    }
}

fn generate(args: &GenerateArgs) -> Result<ExitCode> {
    let compiled = compile_bundle(None)?;
    let ir = &compiled.ir;
    let typ = sidex_fuzz::lookup_type(ir, &args.type_path).ok_or_eyre(format!(
        "no definition matches `{}` — expected `bundle::schema::Name`",
        args.type_path
    ))?;

    let mut config = Config::default();
    config.max_depth = args.max_depth.unwrap_or(config.max_depth);
    config.max_collection_len = args.max_collection_len.unwrap_or(config.max_collection_len);
    config.max_string_len = args.max_string_len.unwrap_or(config.max_string_len);
    let mut rng = match args.seed {
        Some(seed) => ChaCha8Rng::seed_from_u64(seed),
        None => ChaCha8Rng::from_entropy(),
    };

    let mut stdout = io::stdout().lock();
    for _ in 0..args.count {
        let mut source = Source::from_seed(rng.next_u64());
        let value = compiled.run(|| sidex_fuzz::generate(ir, &typ, &mut source, &config))?;
        if args.pretty {
            serde_json::to_writer_pretty(&mut stdout, &value)?;
        } else {
            serde_json::to_writer(&mut stdout, &value)?;
        }
        writeln!(stdout)?;
    }
    Ok(ExitCode::SUCCESS)
}
