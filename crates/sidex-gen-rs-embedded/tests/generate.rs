//! Tests for the generator settings.

use sidex_gen_rs_embedded::Config;
use sidex_gen_rs_embedded::EmbeddedRustGenerator;

/// Selecting a group generates its definitions and the definitions they use, and skips
/// schemas without any.
#[test]
fn groups() {
    let config = Config {
        groups: vec!["client".to_owned()],
        ..Config::default()
    };
    let files = sidex_testing::compile_dir("../../tests/json")
        .generate(&EmbeddedRustGenerator, &config)
        .unwrap();
    let code = &files["mod.rs"];
    for name in ["SyncChanges", "Page", "Change", "Item", "ItemId"] {
        assert!(
            code.contains(&format!("pub struct {name} "))
                || code.contains(&format!("pub enum {name} ")),
            "{name}"
        );
    }
    assert!(code.contains("pub mod groups"));
    assert!(!code.contains("pub mod data"));
}
