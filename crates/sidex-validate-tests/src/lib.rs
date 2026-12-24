//! End-to-end tests for validation rules in generated Rust code.
//!
//! The fixture bundle at `bundle/` is generated at build time via
//! `sidex-build-rs`. The generated types carry their rules in their shapes,
//! which [`sidex::validation::validate`] checks.

#![allow(missing_docs, reason = "the test bundle has no documentation")]

sidex::include_bundle!(pub validate_tests);

#[cfg(test)]
mod tests {
    use sidex::types::Map;
    use sidex::types::Seq;
    use sidex::validation::ValidationReport;
    use sidex::validation::validate;

    use crate::validate_tests::data::*;

    fn ok_user() -> User {
        User {
            email: "test@example.com".into(),
            age: 30,
            nickname: Some("rusty".into()),
            tags: Seq::from(vec!["alpha".into()]),
            attributes: Map::new(),
        }
    }

    /// Returns whether the report has an error with the given path and code.
    fn has_error(report: &ValidationReport, path: &str, code: &str) -> bool {
        report
            .errors()
            .iter()
            .any(|error| error.path().to_string() == path && error.code() == code)
    }

    /// Rules apply to numbers and to the sizes of strings, sequences, and maps, and to
    /// optional fields only if they are present.
    #[test]
    fn field_rules() {
        validate(&ok_user()).unwrap();
        validate(&User {
            nickname: None,
            ..ok_user()
        })
        .unwrap();

        let tags = |count| (0..count).map(|i| format!("t{i}").into()).collect();
        let attributes = |count| {
            (0..count)
                .map(|i| (format!("k{i}").into(), "".into()))
                .collect()
        };
        for (user, path, code) in [
            (
                User {
                    email: "".into(),
                    ..ok_user()
                },
                "email",
                "min_size",
            ),
            (
                User {
                    email: "a".repeat(255).into(),
                    ..ok_user()
                },
                "email",
                "max_size",
            ),
            (
                User {
                    age: 200,
                    ..ok_user()
                },
                "age",
                "max",
            ),
            (
                User {
                    nickname: Some("".into()),
                    ..ok_user()
                },
                "nickname",
                "min_size",
            ),
            (
                User {
                    tags: tags(0),
                    ..ok_user()
                },
                "tags",
                "min_size",
            ),
            (
                User {
                    tags: tags(16),
                    ..ok_user()
                },
                "tags",
                "max_size",
            ),
            (
                User {
                    attributes: attributes(40),
                    ..ok_user()
                },
                "attributes",
                "max_size",
            ),
        ] {
            let report = validate(&user).unwrap_err();
            assert!(has_error(&report, path, code), "{path} {code}: {report}");
        }
    }

    /// The message of a rule replaces the default message.
    #[test]
    fn custom_message() {
        let user = User {
            email: "".into(),
            ..ok_user()
        };
        let report = validate(&user).unwrap_err();
        assert_eq!(
            report.errors()[0].message(),
            "Email length is out of range."
        );
    }

    /// The errors of wrappers have the path of the wrapper.
    #[test]
    fn wrapper_rules() {
        let report = validate(&Slug("a".repeat(65).into())).unwrap_err();
        assert!(has_error(&report, "", "max_size"), "{report}");
        validate(&Slug("hello-world".into())).unwrap();
    }

    /// The code of a rule replaces the default code.
    #[test]
    fn custom_code() {
        let report = validate(&CodeOnly {
            code: "lowercase".into(),
        })
        .unwrap_err();
        assert!(has_error(&report, "code", "format:order"), "{report}");
        validate(&CodeOnly {
            code: "AB-1234".into(),
        })
        .unwrap();
    }

    /// Reports contain all violations instead of only the first one.
    #[test]
    fn report_has_every_violation() {
        let report = validate(&User {
            email: "".into(),
            age: 200,
            ..ok_user()
        })
        .unwrap_err();
        assert!(has_error(&report, "email", "min_size"), "{report}");
        assert!(has_error(&report, "age", "max"), "{report}");
    }
}
