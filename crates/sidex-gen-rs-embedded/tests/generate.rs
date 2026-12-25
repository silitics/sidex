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

/// Definitions with a configured Rust type become aliases of it, which take the lifetime
/// of the configured type.
#[test]
fn configured_types() {
    let (bundle, _) = sidex_testing::compile_text(
        "record Page<T> { items: [T] } record Count { value: u8 } record User { \
         pages: Page<Count>, count: Count }",
    );
    let path = |name| format!("{}::{name}", schema_path(&bundle));
    let table = [
        (path("Page"), "crate::Page<'a>".to_owned()),
        (path("Count"), "crate::Count".to_owned()),
    ];
    let mut config = Config::default();
    config.types.table.extend(table);
    let files = bundle.generate(&EmbeddedRustGenerator, &config).unwrap();
    let code = files["mod.rs"].replace(' ', "");
    assert!(
        code.contains("pubtypePage<'a,T>=crate::Page<'a,T,>;"),
        "{code}"
    );
    assert!(code.contains("pubtypeCount=crate::Count;"), "{code}");
    assert!(code.contains("pubstructUser<'a,>{"), "{code}");
    assert!(
        code.contains("pubpages:crate::Page<'a,crate::Count,>,"),
        "{code}"
    );
}

/// Path of the schema with the definition `User`.
fn schema_path(bundle: &sidex_testing::CompiledBundle) -> String {
    let def = bundle.def("User");
    let path = bundle.ir.def_path(def);
    format!("::{}::{}", path.bundle, path.schema)
}
