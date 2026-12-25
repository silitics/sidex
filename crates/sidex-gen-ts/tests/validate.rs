//! Tests for the `validate` plugin.

use std::collections::BTreeMap;

use sidex_gen_ts::TsGenerator;
use sidex_gen_ts::config::Config;

mod node;

/// Path and code of each violation by name of the case.
type Violations<'a> = BTreeMap<&'a str, Vec<[&'a str; 2]>>;

/// The generated validators report the violations of all kinds of rules.
#[test]
fn validators_report_violations() {
    let Some(project) = node::Project::new() else {
        return;
    };
    let config = Config {
        plugins: vec!["validate".to_owned()],
        ..Config::default()
    };
    let files = sidex_testing::compile_dir("tests/validate_fixture")
        .generate(&TsGenerator::new(), &config)
        .unwrap();
    project.add("generated", &files);
    let output = project.run(include_str!("validate_driver.ts"));
    let violations: Violations = serde_json::from_str(&output).unwrap();
    let expected = [
        ("user", vec![]),
        ("user with an empty email", vec![["email", "min_size"]]),
        ("user with a large age", vec![["age", "max"]]),
        (
            "user with an empty nickname",
            vec![["nickname", "min_size"]],
        ),
        ("custom code", vec![["code", "format:order"]]),
        ("wrapper", vec![]),
        ("wrapper with an empty value", vec![["", "min_size"]]),
        ("character outside the basic plane", vec![]),
        ("carriage return", vec![]),
        ("newline", vec![["", "regex"]]),
        ("uppercase umlauts", vec![]),
        ("lowercase umlauts", vec![["", "regex"]]),
        ("Arabic digits", vec![]),
        ("letters instead of digits", vec![["", "regex"]]),
        ("word with umlauts", vec![]),
        ("two words", vec![["", "regex"]]),
        ("range without optional fields", vec![]),
        ("range in the wrong order", vec![["", "invalid"]]),
        ("range with a large step", vec![["", "invalid"]]),
        ("range with a long owner", vec![["", "max_size"]]),
        ("inline record", vec![]),
        ("small inline record", vec![["", "invalid"]]),
        ("strings in order", vec![]),
        ("strings with a common prefix", vec![]),
        ("equal strings", vec![["", "invalid"]]),
        ("blob", vec![]),
        ("blob with a wrong size", vec![["data", "eq_size"]]),
        ("email", vec![]),
        ("empty email", vec![["", "min_size"]]),
        ("large age", vec![["", "max"]]),
        ("limits", vec![]),
        ("limits with a large size", vec![["maxSize", "max"]]),
        ("limits with a forbidden ratio", vec![["ratio", "ne"]]),
        ("limits in the wrong order", vec![["", "invalid"]]),
        ("interval in the wrong order", vec![["", "invalid"]]),
        ("wrapped interval in the wrong order", vec![["", "invalid"]]),
    ];
    assert_eq!(violations, BTreeMap::from(expected));
}

/// Rules without an equivalent in TypeScript are errors.
#[test]
fn unsupported_rules_are_errors() {
    for (schema, message) in [
        (
            r#"#[validate({ matches(_, "(?i)a") })] wrapper Name: string"#,
            "does not support inline flags",
        ),
        (
            "#[validate({ _.last <= 1 })] record Item { first: i32 }",
            "`Item` has no field `last`",
        ),
        (
            "#[validate({ _.size <= 1 })] wrapper Age: u32",
            "do not support the size",
        ),
    ] {
        let config = Config {
            plugins: vec!["validate".to_owned()],
            ..Config::default()
        };
        let (bundle, _) = sidex_testing::compile_text(schema);
        let error = bundle
            .generate(&TsGenerator::new(), &config)
            .unwrap_err()
            .to_string();
        assert!(error.contains(message), "{error}");
    }
}
