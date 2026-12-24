//! Tests for the checks of `#[json(…)]` attributes.

/// JSON inline fields reject nonrecords before any generator runs.
#[test]
fn rejects_nonrecord_json_inline_fields() {
    for typ in [
        "string",
        "json",
        "[string]",
        "[string: json]",
        "Choice",
        "Native",
        "Alias<string>",
        "Wrapped<Alias<string>>",
        "T",
    ] {
        let source = format!(
            "alias Alias<T>: T\nwrapper Wrapped<T>: T\n\
             variant Choice {{ Case: string }}\nopaque Native\n\
             record Envelope<T> {{ #[json(inline)] payload: {typ}, other: T }}\n"
        );
        assert_eq!(
            errors(&source),
            ["`#[json(inline)]` requires a record type, or an alias or wrapper of a record."],
            "{typ}"
        );
    }
}

/// Optional inline fields are rejected even when their record has no required fields.
#[test]
fn rejects_optional_json_inline_fields() {
    for fields in ["value: string", "value?: string", ""] {
        let source = format!(
            "record Payload {{ {fields} }}\n\
             record Envelope {{ #[json(inline)] payload?: Payload }}\n"
        );
        assert_eq!(
            errors(&source),
            ["`#[json(inline)]` requires a nonoptional field."],
            "{fields}",
        );
    }
}

/// Wire names must be unique after every naming override and recursive flattening.
#[test]
fn rejects_duplicate_json_field_names() {
    for (source, duplicate, other) in [
        (
            r#"record Envelope { value: string, #[json(name = "value")] other?: string }"#,
            "Envelope.other",
            "Envelope.value",
        ),
        (
            r#"#[json(rename_all = "lowercase")] record Envelope { value: string, VALUE: string }"#,
            "Envelope.VALUE",
            "Envelope.value",
        ),
        (
            r#"record Envelope { value: string, #[json(rename = "lowercase")] VALUE: string }"#,
            "Envelope.VALUE",
            "Envelope.value",
        ),
        (
            "record Payload { value: string } record Envelope { value: string, #[json(inline)] payload: Payload }",
            "Envelope.payload.value",
            "Envelope.value",
        ),
        (
            "record Payload { value: string } record Envelope { #[json(inline)] payload: Payload, value: string }",
            "Envelope.value",
            "Envelope.payload.value",
        ),
        (
            "record Payload { value: string } record Nested { #[json(inline)] payload: Payload } record Envelope { #[json(inline)] first: Nested, #[json(inline)] second: Nested }",
            "Envelope.second.payload.value",
            "Envelope.first.payload.value",
        ),
        (
            r#"record Payload { #[json(name = "value")] renamed: string } record Envelope { #[json(inline)] payload: Payload, value: string }"#,
            "Envelope.value",
            "Envelope.payload.renamed",
        ),
        (
            "record Payload<T> { value: T } alias Alias<T>: T wrapper Wrapped<T>: T record Nested<T> { #[json(inline)] payload: Wrapped<Alias<Wrapped<Payload<T>>>> } record Envelope { value: string, #[json(inline)] nested: Alias<Nested<string>> }",
            "Envelope.nested.payload.value",
            "Envelope.value",
        ),
    ] {
        assert_eq!(
            errors(source),
            [format!(
                "JSON field name `value` occurs more than once: `{duplicate}` conflicts with `{other}`."
            )],
            "{source}",
        );
    }
}

/// Aliases must be unique across all keys in a flattened object.
#[test]
fn rejects_duplicate_json_aliases() {
    for (source, alias) in [
        (
            r#"record R { #[json(alias("threadId"))] thread_id: string }"#,
            "threadId",
        ),
        (
            r#"record R { #[json(name = "id", alias("id"))] thread_id: string }"#,
            "id",
        ),
        (
            r#"record R { #[json(alias("old", "old"))] id: string }"#,
            "old",
        ),
        (
            r#"record R { #[json(alias("old"))] #[json(alias("old"))] id: string }"#,
            "old",
        ),
        (
            r#"#[json(rename_all = "snake_case")] record R { #[json(alias("thread_id"))] thread_id: string }"#,
            "thread_id",
        ),
    ] {
        assert_eq!(
            errors(source),
            [format!(
                "JSON field alias `{alias}` repeats the field's name or another alias."
            )],
            "{source}"
        );
    }

    for (source, field, other) in [
        (
            r#"record R { #[json(alias("old"))] id: string, old: string }"#,
            "R.old",
            "R.id",
        ),
        (
            r#"record R { old: string, #[json(alias("old"))] id: string }"#,
            "R.id",
            "R.old",
        ),
        (
            r#"record R { #[json(alias("old"))] id: string, #[json(alias("old"))] other: string }"#,
            "R.other",
            "R.id",
        ),
        (
            r#"record P { #[json(alias("old"))] id: string } record R { old: string, #[json(inline)] p: P }"#,
            "R.p.id",
            "R.old",
        ),
        (
            r#"record P { old: string } record R { #[json(alias("old"))] id: string, #[json(inline)] p: P }"#,
            "R.p.old",
            "R.id",
        ),
        (
            r#"record P<T> { #[json(alias("old"))] id: T } record R { #[json(inline)] p: P<string>, old: string }"#,
            "R.old",
            "R.p.id",
        ),
        (
            r#"record P { #[json(alias("old"))] id: string } #[json(tag = "old")] variant V { Case: P }"#,
            "V::Case.id",
            "V::Case tag",
        ),
    ] {
        assert_eq!(
            errors(source),
            [format!(
                "JSON field name `old` occurs more than once: `{field}` conflicts with `{other}`."
            )],
            "{source}"
        );
    }
}

/// Aliases are string literals of fields with a key.
#[test]
fn rejects_malformed_json_aliases() {
    for (source, error) in [
        (
            r#"record P { id: string } record R { #[json(inline, alias("old"))] p: P }"#,
            "`#[json(alias(...))]` cannot be used on an inline field.",
        ),
        (
            r#"record R { #[json(alias = "old")] id: string }"#,
            "Expected items between parentheses, `name(…)`.",
        ),
        (
            "record R { #[json(alias(123))] id: string }",
            "Expected a string literal.",
        ),
        (
            "record R { #[json(alias(old))] id: string }",
            "Expected a string literal.",
        ),
    ] {
        assert_eq!(errors(source), [error], "{source}");
    }
}

/// Inline fields accept substituted generics and reuse across separate objects.
#[test]
fn accepts_record_json_inline_fields() {
    let source = r#"
        record Payload<T> { value: T, note?: string }
        alias Alias<T>: T
        wrapper Wrapped<T>: T
        record Direct<T> { #[json(inline)] direct: Payload<T> }
        record Aliased { #[json(inline)] aliased: Alias<Payload<string>> }
        record WrappedEnvelope<T> {
            #[json(inline)]
            wrapped: Wrapped<Alias<Wrapped<Payload<T>>>>,
        }
        record Nested<T> {
            #[json(inline)]
            direct: Direct<T>,
            next?: Nested<T>,
        }
        record SeparateObjects { first: Direct<string>, second: Direct<string> }
    "#;
    assert_eq!(errors(source), Vec::<String>::new());
}

/// Renaming removes collisions, and inline field names do not become wire keys.
#[test]
fn accepts_distinct_json_field_names() {
    let source = r#"
        #[json(rename_all = "snake_case")]
        record Payload { display_name: string }
        record Extra { #[json(rename = "UPPERCASE")] display_name: string }
        record Envelope {
            display_name: string,
            #[json(name = "value", rename = "lowercase")]
            VALUE: string,
            #[json(name = "other")]
            value: string,
            #[json(inline, name = "value")]
            payload: Payload,
            #[json(inline)]
            extra: Extra,
        }
    "#;
    assert_eq!(errors(source), Vec::<String>::new());
}

/// Flattening a record that is inlined into itself would never end.
#[test]
fn rejects_recursive_json_inline_fields() {
    for source in [
        "record A { value: string, #[json(inline)] a: A }",
        "wrapper W: A record A { #[json(inline)] w: W } variant V { A: A }",
        "record A { #[json(inline)] b: B } record B { #[json(inline)] c: C, b?: B } record C { c?: C }
         record D { #[json(inline)] a: A, #[json(inline)] d: D }",
    ] {
        let errors = errors(source);
        assert_eq!(errors.len(), 1, "{source} {errors:?}");
        assert!(errors[0].contains("is inlined into itself"), "{errors:?}");
    }
}

/// The JSON names of cases must tell them apart unless the payload does.
#[test]
fn rejects_duplicate_json_case_names() {
    let source = r#"variant V { A, #[json(name = "A")] B }"#;
    assert_eq!(
        errors(source),
        ["The cases `A` and `B` have the same JSON name `A`."]
    );
    let source =
        r#"#[json(tagged = implicitly)] variant V { A: string, #[json(name = "A")] B: u8 }"#;
    assert_eq!(errors(source), [""; 0]);
}

/// The tag and the payload of a case need different keys.
#[test]
fn rejects_equal_json_tag_and_content() {
    for source in [
        r#"#[json(tagged = adjacently, tag = "x", content = "x")] variant V { A: string }"#,
        r#"#[json(tag = "content")] variant V { A: string }"#,
        r#"#[json(tag = "x")] variant V { #[json(content = "x")] A: P } record P {}"#,
    ] {
        let errors = errors(source);
        assert!(
            matches!(&errors[..], [error] if error.contains("have the same JSON name")),
            "{source} {errors:?}"
        );
    }
}

/// Arguments of opaque types are checked like all others.
#[test]
fn rejects_unknown_json_types() {
    for source in [
        r#"#[json(type = "strnig")] opaque A"#,
        "#[json(type = 5)] opaque A",
    ] {
        assert_eq!(errors(source).len(), 1, "{source}");
    }
}

/// Internal tags reserve their key across renamed and nested generic payload fields.
#[test]
fn rejects_json_tag_collisions() {
    for (payload, path) in [
        ("record Payload<T> { kind: T }", "Choice::Case.kind"),
        (
            r#"record Payload<T> { #[json(name = "kind")] value: T }"#,
            "Choice::Case.value",
        ),
        (
            r#"#[json(rename_all = "lowercase")] record Payload<T> { KIND: T }"#,
            "Choice::Case.KIND",
        ),
        (
            "record Inner<T> { kind: T } record Payload<T> { #[json(inline)] inner: Inner<T> }",
            "Choice::Case.inner.kind",
        ),
    ] {
        let source = format!(
            "{payload}\nalias Alias<T>: T\nwrapper Wrapped<T>: T\n\
             #[json(tag = \"kind\")]
             variant Choice<T> {{ Case: Alias<Payload<T>>, Nested: Wrapped<Payload<T>> }}"
        );
        assert_eq!(
            errors(&source),
            [format!(
                "JSON field name `kind` occurs more than once: `{path}` conflicts with `Choice::Case tag`."
            )],
            "{payload}",
        );
    }
    assert_eq!(
        errors("record Payload { tag: string } variant Choice { Case: Payload }"),
        [
            "JSON field name `tag` occurs more than once: `Choice::Case.tag` conflicts with `Choice::Case tag`."
        ],
    );
}

/// Other tagging modes and separate internal cases keep payload names independent.
#[test]
fn accepts_distinct_json_tag_names() {
    let source = r#"
        record Payload { tag: string }
        #[json(tagged = adjacently)]
        variant Adjacent { Case: Payload }
        #[json(tagged = externally)]
        variant External { Case: Payload }
        #[json(tagged = implicitly)]
        variant Implicit { Case: Payload }
        #[json(tag = "kind")]
        variant Internal { First: Payload, Second: Payload }
        variant Nested { #[json(content = "payload")] Case: Payload }
    "#;
    assert_eq!(errors(source), Vec::<String>::new());
}

/// Fallback cases need a payload and no JSON name, and there is at most one.
#[test]
fn rejects_invalid_json_fallback_cases() {
    for (cases, error) in [
        (
            "#[json(fallback)] Other",
            "`#[json(fallback)]` requires a case with a payload.",
        ),
        (
            r#"#[json(fallback, name = "other")] Other: json"#,
            "`#[json(fallback)]` cannot be combined with `name`, `rename`, or `content`.",
        ),
        (
            r#"#[json(fallback, rename = "lowercase")] Other: json"#,
            "`#[json(fallback)]` cannot be combined with `name`, `rename`, or `content`.",
        ),
        (
            r#"#[json(fallback, content = "value")] Other: json"#,
            "`#[json(fallback)]` cannot be combined with `name`, `rename`, or `content`.",
        ),
        (
            "#[json(fallback)] Other: json, #[json(fallback)] Text: string",
            "Variant `Choice` has more than one `#[json(fallback)]` case: `Other` and `Text`.",
        ),
    ] {
        let source = format!("variant Choice {{ Known, {cases} }}");
        assert_eq!(errors(&source), [error], "{cases}");
    }
}

/// A type argument may add a field with the name of the tag.
#[test]
fn rejects_json_tag_collisions_of_type_arguments() {
    let generic = "variant Choice<T> { Known: T, #[json(fallback)] Other: T }
                   record Tagged { tag: string } record Untagged { name: string }";
    for (usage, is_valid) in [
        ("alias A: Choice<Tagged>", false),
        ("record A<T> { a: Choice<T> } alias B: A<Tagged>", false),
        ("alias A: Choice<Untagged>", true),
        ("alias A: Choice<Wrapped> wrapper Wrapped: Tagged", true),
    ] {
        let error = "JSON field name `tag` occurs more than once: `Choice::Known.tag` conflicts \
                     with `Choice::Known tag`.";
        let expected = if is_valid { &[][..] } else { &[error] };
        assert_eq!(errors(&format!("{generic} {usage}")), expected, "{usage}");
    }
}

/// Keys of maps are strings in JSON.
#[test]
fn rejects_invalid_map_keys() {
    let schema = "opaque Native wrapper Id: uuid wrapper Flag: bool alias Name: string
                  variant Color { Red } record Generic<K, V> { a: [K: V], b: [K: string] }";
    for (typ, name) in [
        ("bool", "bool"),
        ("f64", "f64"),
        ("json", "json"),
        ("[u8]", "Sequence"),
        ("Flag", "Flag"),
        ("Color", "Color"),
    ] {
        for source in [
            format!("{schema} record A {{ a: [{typ}: u8] }}"),
            format!("{schema} record A {{ a: [{typ}: u8], b: Generic<string, u8> }}"),
            format!("{schema} alias A: Generic<{typ}, u8>"),
            format!("{schema} record A<T> {{ a: [{typ}: T] }} alias B: A<u8> alias C: A<string>"),
        ] {
            let error = format!("The type `{name}` cannot be the key of a map.");
            assert_eq!(errors(&source), [error], "{source}");
        }
    }
    for typ in ["string", "u64", "idx", "date", "Id", "Name", "Native"] {
        let source = format!("{schema} record A {{ a: [{typ}: u8], b: Generic<{typ}, u8> }}");
        assert_eq!(errors(&source), Vec::<String>::new(), "{typ}");
    }
}

/// Fallback cases may have any payload, and internal tags do not reserve
/// names in fallback record payloads.
#[test]
fn accepts_json_fallback_cases() {
    let source = r#"
        record Unknown { tag: string }
        variant Internal { Known, #[json(fallback)] Other: Unknown }
        #[json(tagged = externally)]
        variant External { #[json(fallback)] Other: string, Known }
        #[json(tagged = implicitly)]
        variant Implicit { Number: u64, #[json(fallback)] Other: json }
    "#;
    assert_eq!(errors(source), Vec::<String>::new());
}

/// Compiles a schema and returns the messages of all diagnostics.
fn errors(source: &str) -> Vec<String> {
    let (_, report) = sidex_testing::compile_text(source);
    let messages = sidex_testing::messages(&report);
    messages.into_iter().map(ToOwned::to_owned).collect()
}
