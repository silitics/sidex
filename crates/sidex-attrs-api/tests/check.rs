//! Tests for the checks of lifecycles.

use sidex_diagnostics::DiagnosticCtx;

/// Items must be removed in the version that they announce.
#[test]
fn overdue_removals() {
    for source in [
        r#"#[deprecated(note = "x", remove_in = "0.1.0")] record A {}"#,
        r#"record R { #[deprecated(note = "x", remove_in = "0.0.9")] a: u8 }"#,
        r#"variant V { #[deprecated(note = "x", remove_in = "0.1")] A }"#,
    ] {
        let messages = check(source);
        assert!(
            matches!(&messages[..], [message] if message.contains("was scheduled to be removed")),
            "{source} {messages:?}"
        );
    }
    for source in [
        r#"#[deprecated(note = "x", remove_in = "0.2.0")] record A {}"#,
        // Versions of different schemes have no order.
        r#"#[deprecated(note = "x", remove_in = "2020-01-01")] record A {}"#,
    ] {
        assert_eq!(check(source), [""; 0], "{source}");
    }
}

/// Fields cannot be older than their record.
#[test]
fn introductions() {
    let source = |record, field| {
        format!(
            r#"#[since(version = "{record}")] record R {{ #[since(version = "{field}")] a: u8 }}"#
        )
    };
    let messages = check(&source("0.2.0", "0.1.0"));
    assert!(messages[0].contains("appears to predate the record"));
    assert_eq!(check(&source("0.1.0", "0.2.0")), [""; 0]);
}

/// Deprecated and unstable types can only be used by items that are, or whose
/// definition is, deprecated or unstable as well.
#[test]
fn uses() {
    for (attr, message) in [
        (r#"#[deprecated(note = "x")]"#, "uses deprecated type `Old`"),
        ("#[unstable]", "uses unstable type `Old`"),
    ] {
        for source in [
            "record R { a: [Old] }",
            "variant V { A: Old }",
            "wrapper W: Old",
            "alias A: Old",
        ] {
            let messages = check(&format!("{attr} record Old {{}} {source}"));
            assert!(
                matches!(&messages[..], [only] if only.contains(message)),
                "{attr} {source} {messages:?}"
            );
            let messages = check(&format!("{attr} record Old {{}} {attr} {source}"));
            assert_eq!(messages, [""; 0], "{attr} {source}");
        }
        for source in [
            format!("record R {{ {attr} a: Old }}"),
            format!("variant V {{ {attr} A: Old }}"),
        ] {
            let messages = check(&format!("{attr} record Old {{}} {source}"));
            assert_eq!(messages, [""; 0], "{source}");
        }
    }
}

/// Returns the messages of the check for a bundle with version 0.1.0.
fn check(source: &str) -> Vec<String> {
    let (compiled, report) = sidex_testing::compile_text(source);
    assert_eq!(sidex_testing::messages(&report), [""; 0], "{source}");
    let ctx = DiagnosticCtx::new();
    ctx.exec(|| sidex_attrs_api::check(&compiled.ir));
    let report = ctx.report();
    let messages = report.diagnostics().map(|d| d.message().to_owned());
    messages.collect()
}
