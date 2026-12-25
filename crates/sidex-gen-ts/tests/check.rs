//! Tests for the generated checks, which decide whether a value has a type.

use std::fs;
use std::path::Path;

use serde::Serialize;
use sidex::Decode;
use sidex::formats::json;
use sidex::types::Bytes;
use sidex::types::Date;
use sidex::types::Map;
use sidex::types::Str;
use sidex::types::Timestamp;
use sidex::types::Uuid;
use sidex_gen_ts::TsGenerator;
use sidex_gen_ts::config::Config;
use sidex_serde_tests::generated::data::*;
use sidex_testing::CompiledBundle;
use sidex_testing::ir;

mod node;

/// JSON document and whether the check for the type `typ` accepts it.
#[derive(Serialize)]
struct Document {
    typ: String,
    text: String,
    accepted: bool,
}

/// Every definition has a check without any plugins. Types with a custom TypeScript type
/// are still checked against their JSON representation.
#[test]
fn checks_do_not_require_plugins() {
    let files = sidex_testing::compile_dir("tests/check_fixture")
        .generate(
            &TsGenerator::new(),
            &custom_timestamps(&external_identity()),
        )
        .unwrap();
    let code = &files["data.ts"];
    assert!(code.contains("checker<Task>"));
    assert!(code.contains("value is Page<T>"));
    assert!(code.contains("builtin(\"timestamp\")"));
    assert!(code.contains("__bundle_identity.users.User.checker"));
    assert!(code.contains("[\"display.label\""));
    assert!(!code.contains("@sidex/validate"));
}

/// The checks accept the same documents as the generated Rust types.
#[test]
fn checks_agree_with_rust() {
    let Some(project) = node::Project::new() else {
        return;
    };
    let compiled = sidex_testing::compile_dir("tests/check_fixture");
    let add = |name, compiled: &CompiledBundle, config: &Config| {
        let files = compiled.generate(&TsGenerator::new(), config).unwrap();
        project.add(name, &files);
    };
    let config = Config {
        plugins: vec!["validate".to_owned()],
        ..external_identity()
    };
    add("defaults", &compiled, &config);
    add("generated", &compiled, &custom_timestamps(&config));
    let mut bundles = compiled.ir.bundles.iter();
    let identity = bundles.position(|bundle| bundle.metadata.name == "identity");
    let identity = CompiledBundle {
        bundle: ir::BundleIdx::from(identity.unwrap()),
        ..compiled
    };
    add("identity", &identity, &Config::default());
    let json = sidex_testing::compile_dir("../../tests/json");
    add("json", &json, &Config::default());
    let mut documents = documents();
    documents.extend(
        sidex_testing::conformance_documents()
            .into_iter()
            .map(|document| {
                Document {
                    typ: format!("conformance::{}", document.typ),
                    text: document.text,
                    accepted: document.canonical.is_some(),
                }
            }),
    );
    let documents = serde_json::to_string(&documents).unwrap();
    project.run(&include_str!("check_driver.ts").replace("DOCUMENTS", &documents));
}

/// Configuration with the location of the code for the dependency `identity`.
fn external_identity() -> Config {
    Config {
        external: [("identity".to_owned(), "../identity".to_owned())].into(),
        ..Config::default()
    }
}

/// Changes the TypeScript type of timestamps.
fn custom_timestamps(config: &Config) -> Config {
    let mut config = config.clone();
    let path = "::core::builtins::timestamp".to_owned();
    config.types.table.insert(path, "string".to_owned());
    config
}

/// Documents with a known outcome, and documents whose outcome is that of the Rust types.
fn documents() -> Vec<Document> {
    let mut docs = Vec::new();
    for (typ, accepted, texts) in [
        (
            "Task",
            true,
            vec![
                r#"{"title":"a","done":true}"#,
                r#"{"title":"","done":false,"note":"text","future":42}"#,
            ],
        ),
        (
            "Task",
            false,
            vec![
                r#"{"title":1,"done":"false","note":2}"#,
                r#"{"title":"a","done":false,"note":null}"#,
                r#"{}"#,
                r#"[]"#,
            ],
        ),
        ("Empty", true, vec![r#"{"unknown":1}"#]),
        (
            "Ids",
            true,
            vec![r#"["18446744073709551615","+42",9007199254740992]"#],
        ),
        ("Ids", false, vec![r#"["18446744073709551616",-1,"-0"]"#]),
        (
            "Tasks",
            true,
            vec![r#"{"items":[{"title":"x","done":false}]}"#],
        ),
        (
            "Tasks",
            false,
            vec![
                r#"{"items":[{},{"title":1,"done":null}],"next":{"items":false}}"#,
                r#"{"items":[],"next":null}"#,
            ],
        ),
        (
            "Wrapped",
            true,
            vec![r#"{"items":[{"title":"x","done":true}]}"#],
        ),
        (
            "Inline",
            true,
            vec![r#"{"x":1,"y":2,"display.label":"here","future":true}"#],
        ),
        (
            "Inline",
            false,
            vec![
                r#"{"position":{"x":1,"y":2},"display.label":1}"#,
                r#"{"x":1,"y":2,"display.label":"here","optional-value":null}"#,
            ],
        ),
        (
            "Internal",
            true,
            vec![
                r#"{"kind":"no_value","extra":1}"#,
                r#"{"kind":"record","value":{"x":1,"y":2}}"#,
                r#"{"kind":"parameter","title":"a","done":false}"#,
                r#"{"kind":"renamed","payload":{"x":1,"y":2}}"#,
            ],
        ),
        (
            "Internal",
            false,
            vec![
                r#"{"kind":"Record","x":1,"y":2}"#,
                r#"{"kind":"record","x":1,"y":2}"#,
                r#"{"kind":"record","value":{"x":true}}"#,
                r#"{"kind":"parameter"}"#,
                r#"{"kind":1}"#,
            ],
        ),
        (
            "Adjacent",
            true,
            vec![
                r#"{"kind":"Empty","value":1}"#,
                r#"{"kind":"Point","value":{"x":1,"y":2},"extra":1}"#,
            ],
        ),
        (
            "Adjacent",
            false,
            vec![
                r#"{"kind":"Point","x":1,"y":2}"#,
                r#"{"kind":"Point","value":null}"#,
            ],
        ),
        (
            "External",
            true,
            vec![
                r#""no-value""#,
                r#"{"point":{"x":1,"y":2,"extra":1}}"#,
                r#"{"list":{"items":[]}}"#,
            ],
        ),
        (
            "External",
            false,
            vec![
                r#"{"no-value":null}"#,
                r#""point""#,
                r#"{"point":{"x":1,"y":2},"extra":1}"#,
            ],
        ),
        (
            "Implicit",
            true,
            vec![r#""None""#, "127", r#"{"x":1,"y":2,"extra":true}"#],
        ),
        ("Implicit", false, vec!["128", "null", r#"{"x":true}"#]),
        (
            "Opaques",
            true,
            vec![r#"{"nullable":null,"container":[],"unknown":{"free":[1]},"primitive":true}"#],
        ),
        (
            "Opaques",
            false,
            vec![r#"{"nullable":42,"container":1,"unknown":null,"primitive":"1"}"#],
        ),
        (
            "OtherBundle",
            true,
            vec![
                r#"{"user":{"id":"67e55044-10b1-426f-9247-bb680e5fe0c8","value":{"title":"x","done":false}}}"#,
            ],
        ),
        (
            "OtherBundle",
            false,
            vec![r#"{"user":{"id":"invalid","value":{}}}"#],
        ),
        (
            "Forward",
            true,
            vec![r#"{"later":{"previous":{"later":{}}}}"#],
        ),
        ("Forward", false, vec![r#"{"later":{"previous":{}}}"#]),
        (
            "Maps",
            true,
            vec![
                r#"{"signed":{"+001":{"title":"x","done":true}},"unsigned":{"18446744073709551615":"x"},"wrapped":{"42":true},"identifiers":{}}"#,
            ],
        ),
        (
            "Maps",
            false,
            vec![
                r#"{"signed":{"128":{}},"unsigned":{"18446744073709551616":false},"wrapped":{"-0":1},"identifiers":{"bad":"bad"}}"#,
            ],
        ),
    ] {
        docs.extend(texts.into_iter().map(|text| {
            Document {
                typ: typ.into(),
                text: text.into(),
                accepted,
            }
        }));
    }
    // Rust decodes optional null as absent; TypeScript checks the canonical field type.
    for (accepted, text) in [
        (true, r#"{"a":1}"#),
        (true, r#"{"a":1,"b":"text"}"#),
        (false, r#"{"a":1,"b":null}"#),
    ] {
        assert!(json::from_str::<VariantTestRecord>(text).is_ok());
        docs.push(Document {
            typ: "VariantTestRecord".into(),
            text: text.into(),
            accepted,
        });
    }
    builtin_documents(&mut docs);
    rust_cases::<VariantInternallyTagged<Point>>(
        &mut docs,
        "VariantInternallyTaggedPoint",
        &[
            r#"{"tagFieldName":"G","x":1,"y":2}"#,
            r#"{"tagFieldName":"G","defaultContentField":{"x":1,"y":2}}"#,
            r#"{"tagFieldName":"H","x":{"x":1,"y":2}}"#,
        ],
    );
    for prefix in ["", "A", "AA", "AB", "AAA", "AAB", "AAAA", "AAAAA", "AAAAAA"] {
        for padding in 0..=4 {
            let text = serde_json::to_string(&format!("{prefix}{}", "=".repeat(padding))).unwrap();
            let accepted = json::from_str::<Bytes>(&text).is_ok();
            docs.push(Document {
                typ: "bytes".into(),
                text,
                accepted,
            });
        }
    }
    for year in [
        "0000", "9999", "-009999", "-000044", "+009999", "-000000", "+010000",
    ] {
        for day in ["-01-01", "-12-31", "0101"] {
            for time in [
                "T00Z",
                "T23:59:59.999999999Z",
                "T00:00+25:59:59",
                "T23:59:59-25:59:59",
            ] {
                let text = serde_json::to_string(&format!("{year}{day}{time}")).unwrap();
                let accepted = json::from_str::<Timestamp>(&text).is_ok();
                docs.push(Document {
                    typ: "timestamp".into(),
                    text,
                    accepted,
                });
            }
        }
    }
    for offset in [
        "+25:59:59.4",
        "+25:59:59.5",
        "+26",
        "-25:59",
        "+24",
        "+23:59:59.9",
        "+02:30:15.5",
    ] {
        let text = serde_json::to_string(&format!("2026-10-12T12:30{offset}")).unwrap();
        docs.push(Document {
            typ: "timestamp".into(),
            accepted: json::from_str::<Timestamp>(&text).is_ok(),
            text,
        });
    }
    rust_fixtures::<VariantInternallyTagged<i32>>(&mut docs, "VariantInternallyTagged");
    rust_fixtures::<VariantExternallyTagged<i32>>(&mut docs, "VariantExternallyTagged");
    rust_fixtures::<VariantAdjacentlyTagged<i32>>(&mut docs, "VariantAdjacentlyTagged");
    rust_fixtures::<VariantImplicitlyTagged<bool>>(&mut docs, "VariantImplicitlyTagged");
    rust_fixtures::<MaybeRef<u64>>(&mut docs, "MaybeRefInteger");
    rust_fixtures::<MaybeRef<Point>>(&mut docs, "MaybeRefPoint");
    rust_fixtures::<Any>(&mut docs, "Any");
    rust_fixtures::<JsRoundtrip>(&mut docs, "JsRoundtrip");
    rust_fixtures::<RecordFieldNamesDefault>(&mut docs, "RecordFieldNamesDefault");
    rust_fixtures::<RecordFieldNamesScreamingSnake>(&mut docs, "RecordFieldNamesScreamingSnake");
    rust_fixtures::<FallbackInternallyTagged>(&mut docs, "FallbackInternallyTagged");
    rust_fixtures::<FallbackExternallyTagged>(&mut docs, "FallbackExternallyTagged");
    rust_fixtures::<FallbackAdjacentlyTagged>(&mut docs, "FallbackAdjacentlyTagged");
    rust_fixtures::<FallbackImplicitlyTagged>(&mut docs, "FallbackImplicitlyTagged");
    // Known cases with invalid payloads and values the payload rejects fail.
    rust_cases::<FallbackInternallyTagged>(
        &mut docs,
        "FallbackInternallyTagged",
        &[r#"{"kind":"B","content":"x"}"#, r#"{"kind":"C","a":true}"#],
    );
    rust_cases::<FallbackExternallyTagged>(
        &mut docs,
        "FallbackExternallyTagged",
        &[r#"{"B":"x"}"#, r#""B""#, r#"{"A":1}"#, r#"{"C":1}"#, "1"],
    );
    rust_cases::<FallbackAdjacentlyTagged>(
        &mut docs,
        "FallbackAdjacentlyTagged",
        &[r#"{"tag":"B"}"#, r#"{"tag":1}"#, r#"{"value":1}"#],
    );
    docs
}

/// Adds the documents for the type `typ` that all languages are tested with.
fn rust_fixtures<T: Decode>(docs: &mut Vec<Document>, typ: &str) {
    for entry in fs::read_dir(Path::new("../../tests/json/expected").join(typ)).unwrap() {
        let text = fs::read_to_string(entry.unwrap().path()).unwrap();
        assert!(json::from_str::<T>(&text).is_ok(), "{typ}: {text}");
        docs.push(Document {
            typ: typ.into(),
            text,
            accepted: true,
        });
    }
}

/// Adds documents that are accepted if Rust can decode them as `T`.
fn rust_cases<T: Decode>(docs: &mut Vec<Document>, typ: &str, cases: &[&str]) {
    for text in cases {
        docs.push(Document {
            typ: typ.into(),
            text: (*text).into(),
            accepted: json::from_str::<T>(text).is_ok(),
        });
    }
}

/// Adds documents for the built-in types.
fn builtin_documents(docs: &mut Vec<Document>) {
    rust_cases::<i8>(docs, "i8", &["-128", "127", "-129", "128", "\"1\"", "true"]);
    rust_cases::<i16>(docs, "i16", &["-32768", "32767", "32768"]);
    rust_cases::<i32>(docs, "i32", &["-2147483648", "2147483647", "2147483648"]);
    rust_cases::<u8>(docs, "u8", &["0", "255", "-1", "256"]);
    rust_cases::<u16>(docs, "u16", &["65535", "65536"]);
    rust_cases::<u32>(docs, "u32", &["4294967295", "4294967296"]);
    rust_cases::<i64>(
        docs,
        "i64",
        &[
            "9007199254740992",
            "\"+42\"",
            "\"-9223372036854775808\"",
            "\"9223372036854775807\"",
            "\"9223372036854775808\"",
            "\"-0\"",
            "\"1\\n\"",
        ],
    );
    rust_cases::<u64>(
        docs,
        "u64",
        &[
            "9007199254740992",
            "\"+42\"",
            "\"18446744073709551615\"",
            "\"18446744073709551616\"",
            "\"-0\"",
            "\" 1\"",
        ],
    );
    rust_cases::<usize>(docs, "idx", &["0", "-1", "9007199254740992"]);
    rust_cases::<f32>(
        docs,
        "f32",
        &[
            "3.4028235e38",
            "3.5e38",
            "1e100",
            "\"NaN\"",
            "\"Infinity\"",
            "\"+Infinity\"",
            "\"-Infinity\"",
            "\"1\"",
        ],
    );
    rust_cases::<f64>(docs, "f64", &["1", "\"NaN\"", "\"infinity\"", "null"]);
    rust_cases::<Bytes>(
        docs,
        "bytes",
        &[
            "\"\"",
            "\"AA==\"",
            "\"AA\"",
            "\"AP8=\"",
            "\"AB==\"",
            "\"AAF=\"",
            "\"A\"",
            "\"AA=\"",
            "\"AA==\\n\"",
        ],
    );
    rust_cases::<Uuid>(
        docs,
        "uuid",
        &[
            "\"67E55044-10B1-426F-9247-BB680E5FE0C8\"",
            "\"67e5504410b1426f9247bb680e5fe0c8\"",
            "\"67e55044-10b1-426f-9247-bb680e5fe0c8\\n\"",
        ],
    );
    rust_cases::<Date>(
        docs,
        "date",
        &[
            "\"2024-02-29\"",
            "\"2026-02-29\"",
            "\"-000044-03-15\"",
            "\"+0099991231\"",
            "\"20261012\"",
            "\"2026-10-12[Europe/Paris]\"",
            "\"2026-10-12[u-ca=iso8601]\"",
            "\"2026-10-12[!u-ca=iso8601]\"",
            "\"2026-10-12T00:00Z\"",
        ],
    );
    rust_cases::<Timestamp>(
        docs,
        "timestamp",
        &[
            "\"2026-10-12T10:30:00.123456789+02:00\"",
            "\"20261012t1030z\"",
            "\"2026-10-12 10Z\"",
            "\"2026-10-12T10:30:60Z\"",
            "\"2026-10-12T10:30:00+02:30:15.5[Europe/Paris]\"",
            "\"2026-02-30T00:00Z\"",
            "\"2026-10-12T24:00Z\"",
            "\"2026-10-12T10:30\"",
            "\"2026-10-12T10:30Z\\n\"",
        ],
    );
    rust_cases::<Map<i8, Str>>(
        docs,
        "i8map",
        &[
            r#"{"-128":"a","+127":"b","0001":"c"}"#,
            r#"{"128":"a","-129":"b"}"#,
            r#"{"1.0":"a"}"#,
        ],
    );
}
