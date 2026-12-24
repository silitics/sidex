//! Integration tests for the `opaque_lowering` config flag.

use std::path::PathBuf;

use sidex_core::ir;
use sidex_core::transformer::Transformer;
use sidex_gen_rs::RustGenerator;
use sidex_gen_rs::config::Config;
use sidex_gen_rs::config::OpaqueLowering;

fn load_fixture() -> (ir::Ir, ir::BundleIdx) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let ctx = sidex_diagnostics::DiagnosticCtx::new();
    ctx.exec(|| {
        let mut transformer = Transformer::new();
        let bundle = transformer
            .load_bundle_recursive(&path)
            .expect("fixture bundle loads");
        let unit = transformer.transform(bundle);
        (unit, bundle)
    })
}

fn render(cfg: Config) -> String {
    let (unit, bundle) = load_fixture();
    let tokens = RustGenerator::new()
        .generate_bundle(&cfg, &unit, bundle)
        .expect("generation succeeds");
    tokens.to_string()
}

/// Strip whitespace differences so token-stream-formatted output is comparable
/// to the patterns we care about.
fn normalize(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn render_normalized(cfg: Config) -> String {
    normalize(&render(cfg))
}

#[test]
fn native_mode_uses_rust_typ_attribute() {
    let out = render_normalized(Config::default());
    // The `#[rust(typ = "uuid::Uuid")]` attribute drives the lowering.
    assert!(
        out.contains("type Uuid < > = uuid :: Uuid"),
        "expected uuid::Uuid alias, got:\n{out}"
    );
}

#[test]
fn json_mode_overrides_rust_typ_attribute() {
    // With opaque_lowering = "json", the `#[rust(typ)]` is ignored. `Uuid`
    // has no JSON attribute, so it falls back to a freeform value.
    let cfg = Config {
        opaque_lowering: OpaqueLowering::Json,
        ..Default::default()
    };
    let out = render_normalized(cfg);
    assert!(
        !out.contains("uuid :: Uuid"),
        "rust.typ should be ignored in JSON mode, but uuid::Uuid appeared:\n{out}"
    );
    assert!(
        out.contains("type Uuid < > = :: sidex :: types :: JsonValue"),
        "Uuid should alias to sidex::types::JsonValue, got:\n{out}"
    );
}

#[test]
fn json_mode_lowers_string_to_native_string() {
    let cfg = Config {
        opaque_lowering: OpaqueLowering::Json,
        ..Default::default()
    };
    let out = render_normalized(cfg);
    assert!(
        out.contains("type Email < > = :: sidex :: types :: Str"),
        "Email should alias to Str, got:\n{out}"
    );
}

#[test]
fn json_mode_lowers_nullable_string_to_option() {
    let cfg = Config {
        opaque_lowering: OpaqueLowering::Json,
        ..Default::default()
    };
    let out = render_normalized(cfg);
    assert!(
        out.contains(
            "type NullableTimestamp < > = :: std :: option :: Option < :: sidex :: types :: Str >"
        ),
        "NullableTimestamp should alias to Option<Str>, got:\n{out}"
    );
}

#[test]
fn json_mode_lowers_any_to_value() {
    let cfg = Config {
        opaque_lowering: OpaqueLowering::Json,
        ..Default::default()
    };
    let out = render_normalized(cfg);
    assert!(
        out.contains("type Anything < > = :: sidex :: types :: JsonValue"),
        "Anything should alias to sidex::types::JsonValue, got:\n{out}"
    );
}

#[test]
fn json_mode_lowers_multi_union_to_value() {
    let cfg = Config {
        opaque_lowering: OpaqueLowering::Json,
        ..Default::default()
    };
    let out = render_normalized(cfg);
    assert!(
        out.contains("type StringOrNumber < > = :: sidex :: types :: JsonValue"),
        "StringOrNumber should fall back to sidex::types::JsonValue, got:\n{out}"
    );
}
