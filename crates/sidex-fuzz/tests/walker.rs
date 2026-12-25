//! Tests for the shape of the values generated for each kind of type.

use std::collections::HashSet;
use std::mem;

use serde_json::Value;
use sidex_fuzz::Config;
use sidex_fuzz::Source;

/// Equal seeds produce equal values.
#[test]
fn values_are_deterministic() {
    assert_eq!(samples("Point", 50), samples("Point", 50));
}

/// Records have a value for every required field, and floats include the non-finite
/// numbers, which are strings.
#[test]
fn floats() {
    let mut strings = HashSet::new();
    for value in samples("Point", 500) {
        assert_eq!(value.as_object().unwrap().len(), 2);
        for field in [&value["x"], &value["y"]] {
            match field {
                Value::Number(_) => {}
                Value::String(text) => {
                    strings.insert(text.clone());
                }
                _ => panic!("expected a float, got {field}"),
            }
        }
    }
    let expected = ["NaN", "+Infinity", "-Infinity"].map(ToOwned::to_owned);
    assert_eq!(strings, HashSet::from(expected));
}

/// Values of type `f32` are written with the fewest digits that identify them. Otherwise,
/// decoding and encoding them again would yield different text.
#[test]
fn single_precision_floats_survive_a_round_trip() {
    for value in samples("F32Point", 500) {
        for field in [&value["x"], &value["y"]] {
            // Non-finite floats are strings.
            let Some(number) = field.as_f64() else {
                continue;
            };
            assert_eq!(number.to_string(), (number as f32).to_string());
        }
    }
}

/// Optional fields are sometimes missing, required fields never.
#[test]
fn optional_fields() {
    let values = samples("OptFields", 50);
    assert!(values.iter().all(|value| value.get("required").is_some()));
    assert!(values.iter().any(|value| value.get("maybe").is_some()));
    assert!(values.iter().any(|value| value.get("maybe").is_none()));
}

/// Externally tagged variants are the name of a case or an object with one field.
#[test]
fn externally_tagged_variant() {
    let mut seen_unit = false;
    let mut seen_data = false;
    for value in samples("ExternallyTagged", 30) {
        if let Value::Object(object) = &value {
            assert!(object.keys().eq(["Data"]));
            seen_data = true;
        } else {
            assert_eq!(value, "Unit");
            seen_unit = true;
        }
    }
    assert!(seen_unit && seen_data);
}

/// Adjacently tagged variants use the field names in the schema.
#[test]
fn adjacently_tagged_variant() {
    for value in samples("AdjacentlyTagged", 30) {
        match value["kind"].as_str() {
            Some("Unit") => {}
            Some("Data") => assert!(value.get("data").is_some()),
            _ => panic!("unexpected tag in {value}"),
        }
    }
}

/// Internally tagged variants contain the fields of records next to the tag.
#[test]
fn internally_tagged_variant() {
    let values = samples("InternallyTagged", 30);
    let mut records = values
        .iter()
        .filter(|value| value["kind"] == "AsRecord")
        .peekable();
    assert!(records.peek().is_some());
    assert!(records.all(|value| value.get("x").is_some() && value.get("y").is_some()));
}

/// Implicitly tagged variants are the payload of a case.
#[test]
fn implicitly_tagged_variant() {
    let values = samples("ImplicitlyTagged", 30);
    assert!(
        values
            .iter()
            .all(|value| value.is_string() || value.is_boolean())
    );
    assert!(values.iter().any(Value::is_string));
    assert!(values.iter().any(Value::is_boolean));
}

/// Fallback cases are only chosen if there are no other cases.
#[test]
fn fallback_cases() {
    assert!(
        samples("WithFallback", 30)
            .iter()
            .all(|value| value == "Unit")
    );
    assert!(samples("OnlyFallback", 30).iter().all(Value::is_boolean));
}

/// 64-bit integers cover the full range and are strings beyond 2^53 - 1.
#[test]
fn integers_with_64_bits() {
    const MAX_SAFE: u128 = (1 << 53) - 1;
    let values = samples("BigInts", 300);
    assert!(
        values
            .iter()
            .any(|value| value["s"] == "9223372036854775807")
    );
    for value in values {
        for field in [&value["s"], &value["u"]] {
            let text = field.as_str().map_or(field.to_string(), ToOwned::to_owned);
            let integer: i128 = text.parse().unwrap();
            assert_eq!(
                field.is_string(),
                integer.unsigned_abs() > MAX_SAFE,
                "{field}"
            );
        }
    }
}

/// Opaque types have the JSON type in the schema, or else any type.
#[test]
fn opaque_types() {
    assert!(samples("UuidString", 20).iter().all(Value::is_string));
    let types: HashSet<_> = samples("Uuid", 50).iter().map(mem::discriminant).collect();
    assert!(types.len() > 1);
}

/// Values of recursive types are finite.
#[test]
fn recursive_types() {
    assert!(samples("Tree", 50).iter().all(Value::is_object));
    let ir = sidex_testing::compile_dir("tests/fixtures").ir;
    let typ = sidex_fuzz::lookup_type(&ir, "fuzz_fixture::data::Endless").unwrap();
    let error = sidex_fuzz::sample(&ir, &typ, 0).unwrap_err();
    assert_eq!(error.message(), "`Endless` has no finite values");
    for value in samples("WithoutEndless", 20) {
        assert_eq!(value, serde_json::json!({ "items": [] }));
    }
}

/// Map keys of a wrapped integer are integers.
#[test]
fn wrapped_map_keys() {
    let values = samples("KeyedByUserId", 50);
    let maps = values
        .iter()
        .map(|value| value["items"].as_object().unwrap());
    let keys: Vec<_> = maps.flat_map(|map| map.keys()).collect();
    assert!(!keys.is_empty());
    assert!(keys.iter().all(|key| key.parse::<u32>().is_ok()));
}

/// Generates `count` values of the type called `name` in the fixture bundle.
fn samples(name: &str, count: u64) -> Vec<Value> {
    let ir = sidex_testing::compile_dir("tests/fixtures").ir;
    let typ = sidex_fuzz::lookup_type(&ir, &format!("fuzz_fixture::data::{name}")).unwrap();
    let sample = |seed| {
        let mut source = Source::from_seed(seed);
        sidex_fuzz::generate(&ir, &typ, &mut source, &Config::default()).unwrap()
    };
    (0..count).map(sample).collect()
}
