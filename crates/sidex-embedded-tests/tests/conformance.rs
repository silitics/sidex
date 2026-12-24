//! Checks that the `sidex` crate and the embedded runtime treat documents like the other
//! languages.

use serde_json::Value;
use sidex_embedded_tests::generated::conformance as embedded;
use sidex_serde_tests::generated::conformance as standard;

/// Reads a document with each runtime and returns what it writes, or [`None`] if it
/// rejects the document.
fn round_trip(typ: &str, text: &str) -> [Option<String>; 2] {
    macro_rules! dispatch {
        ($($name:ident $(<$lifetime:lifetime>)?,)*) => {
            match typ {
                $(
                    stringify!($name) => [
                        with_sidex::<standard::$name>(text),
                        with_embedded::<embedded::$name $(<$lifetime>)?>(text),
                    ],
                )*
                _ => panic!("unknown type `{typ}`"),
            }
        };
    }
    dispatch! {
        Scalars<'_>,
        Keys<'_>,
        Collections<'_>,
        Text<'_>,
        Generics<'_>,
        External,
        ExternalFallback<'_>,
        Fallback<'_>,
        Swapped<'_>,
        Inline<'_>,
    }
}

fn with_sidex<T: sidex::Decode + sidex::Encode>(text: &str) -> Option<String> {
    let value = sidex::formats::json::from_str::<T>(text).ok()?;
    Some(sidex::formats::json::to_string(&value).unwrap())
}

fn with_embedded<'a, T: sidex_embedded::Decode<'a> + sidex_embedded::Encode>(
    text: &'a str,
) -> Option<String> {
    let value = sidex_embedded::json::from_str::<T>(text).ok()?;
    let mut buffer = vec![0; sidex_embedded::json::encoded_len(&value).unwrap()];
    sidex_embedded::json::to_slice(&value, &mut buffer).unwrap();
    Some(String::from_utf8(buffer).unwrap())
}

/// Both runtimes accept the same documents and write them in their canonical form.
#[test]
fn documents() {
    let mut failures = Vec::new();
    for document in sidex_testing::conformance_documents() {
        let parse = |text: String| serde_json::from_str::<Value>(&text).unwrap();
        let expected = document.canonical.map(parse);
        for (runtime, output) in ["sidex", "sidex-embedded"]
            .into_iter()
            .zip(round_trip(&document.typ, &document.text))
        {
            let output = output.map(parse);
            if output != expected {
                failures.push(format!(
                    "{runtime}: {}: {} becomes {output:?} instead of {expected:?}",
                    document.typ, document.text,
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
