//! Samples of scalar values.
//!
//! Every type has a table of values that are likely to expose bugs, such as the
//! limits of integer types. The simplest value comes first.

use serde_json::Value;
use sidex_ir as ir;

use crate::source::Source;

const I8: &[i8] = &[0, 1, -1, i8::MAX, i8::MIN, i8::MAX - 1, i8::MIN + 1, 2];
const I16: &[i16] = &[
    0,
    1,
    -1,
    i16::MAX,
    i16::MIN,
    i16::MAX - 1,
    i16::MIN + 1,
    127,
    -128,
];
const I32: &[i32] = &[
    0,
    1,
    -1,
    i32::MAX,
    i32::MIN,
    i32::MAX - 1,
    i32::MIN + 1,
    65_535,
    -65_536,
];

/// Includes values around ±2^53, beyond which JavaScript numbers lose precision
/// and the JSON representation changes to strings.
const I64: &[i64] = &[
    0,
    1,
    -1,
    i64::MAX,
    i64::MIN,
    i64::MAX - 1,
    i64::MIN + 1,
    1 << 53,
    -(1 << 53),
    (1 << 53) - 1,
    (1 << 53) + 1,
];

const U8: &[u8] = &[0, 1, u8::MAX, u8::MAX - 1, 2, 127, 128];
const U16: &[u16] = &[0, 1, u16::MAX, u16::MAX - 1, 255, 256];
const U32: &[u32] = &[0, 1, u32::MAX, u32::MAX - 1, u16::MAX as u32, 1 << 16];

const U64: &[u64] = &[
    0,
    1,
    u64::MAX,
    u64::MAX - 1,
    1 << 53,
    (1 << 53) - 1,
    (1 << 53) + 1,
    u32::MAX as u64,
    (u32::MAX as u64) + 1,
];

/// The JSON representation is always a number, so values stay below 2^53.
const IDX: &[u64] = &[0, 1, (1 << 53) - 1, u32::MAX as u64, (u32::MAX as u64) + 1];

const F64: &[f64] = &[
    0.0,
    1.0,
    -1.0,
    -0.0,
    f64::MAX,
    f64::MIN,
    f64::MIN_POSITIVE,
    f64::EPSILON,
    2.0,
    -2.0,
    0.5,
    -0.5,
];

const F32: &[f32] = &[
    0.0,
    1.0,
    -1.0,
    -0.0,
    f32::MAX,
    f32::MIN,
    f32::MIN_POSITIVE,
    f32::EPSILON,
    2.0,
    -2.0,
    0.5,
    -0.5,
];

/// Non-finite numbers, which JSON represents as strings.
const NON_FINITE: &[&str] = &["NaN", "+Infinity", "-Infinity"];

/// Base64 representations of byte sequences.
const BYTES: &[&str] = &["", "AA==", "AQID", "/w==", "aGVsbG8="];

const UUID: &[&str] = &[
    "00000000-0000-0000-0000-000000000000",
    "67e55044-10b1-426f-9247-bb680e5fe0c8",
    "ffffffff-ffff-ffff-ffff-ffffffffffff",
];

const TIMESTAMP: &[&str] = &[
    "1970-01-01T00:00:00Z",
    "2024-02-29T12:34:56.789Z",
    "9999-12-30T22:00:00.999999999Z",
];

const DATE: &[&str] = &["1970-01-01", "2024-02-29", "9999-12-31"];

const STRING: &[&str] = &[
    "",
    "a",
    "ASCII text",
    "héllo",
    "\"\\\n\t",
    "\u{0}embedded",
    "🦀",
    "  leading and trailing  ",
];

/// Draws a value of a builtin without type arguments. Returns `None` for `json`
/// and generic builtins.
pub(crate) fn builtin(builtin: ir::Builtin, source: &mut Source) -> Option<Value> {
    Some(match builtin {
        ir::Builtin::String => string(source).into(),
        ir::Builtin::Bytes => (*source.draw_from(BYTES)).into(),
        ir::Builtin::I8 => (*source.draw_from(I8)).into(),
        ir::Builtin::I16 => (*source.draw_from(I16)).into(),
        ir::Builtin::I32 => (*source.draw_from(I32)).into(),
        ir::Builtin::I64 => int64((*source.draw_from(I64)).into()),
        ir::Builtin::U8 => (*source.draw_from(U8)).into(),
        ir::Builtin::U16 => (*source.draw_from(U16)).into(),
        ir::Builtin::U32 => (*source.draw_from(U32)).into(),
        ir::Builtin::U64 => int64((*source.draw_from(U64)).into()),
        ir::Builtin::Idx => (*source.draw_from(IDX)).into(),
        ir::Builtin::F32 => float(source, F32, shortest_f64),
        ir::Builtin::F64 => float(source, F64, f64::from),
        ir::Builtin::Bool => bool(source).into(),
        ir::Builtin::Uuid => (*source.draw_from(UUID)).into(),
        ir::Builtin::Timestamp => (*source.draw_from(TIMESTAMP)).into(),
        ir::Builtin::Date => (*source.draw_from(DATE)).into(),
        ir::Builtin::Json | ir::Builtin::Sequence | ir::Builtin::Map => return None,
    })
}

/// Draws a boolean.
pub(crate) fn bool(source: &mut Source) -> bool {
    *source.draw_from(&[false, true])
}

/// Draws a string.
pub(crate) fn string(source: &mut Source) -> &'static str {
    source.draw_from(STRING)
}

/// Draws a JSON number.
pub(crate) fn number(source: &mut Source) -> f64 {
    *source.draw_from(F64)
}

/// Represents a 64-bit integer as a number or, beyond 2^53 - 1, as a decimal
/// string.
fn int64(value: i128) -> Value {
    const MAX_SAFE: i128 = (1 << 53) - 1;

    match i64::try_from(value) {
        Ok(value) if i128::from(value).abs() <= MAX_SAFE => value.into(),
        _ => value.to_string().into(),
    }
}

/// Draws a value from a table of finite numbers or a non-finite number.
fn float<T: Copy>(source: &mut Source, finite: &[T], to_f64: impl Fn(T) -> f64) -> Value {
    let idx = source.draw_index(finite.len() + NON_FINITE.len());
    match finite.get(idx) {
        Some(value) => to_f64(*value).into(),
        None => NON_FINITE[idx - finite.len()].into(),
    }
}

/// Converts `value` to the `f64` with the same shortest decimal representation.
///
/// The generated value then has the spelling that implementations use after
/// reading it as an `f32`, for instance, `-3.4028235e+38` instead of
/// `-3.4028234663852886e+38`.
fn shortest_f64(value: f32) -> f64 {
    value
        .to_string()
        .parse()
        .expect("the decimal representation of an `f32` is a valid `f64`")
}

#[cfg(test)]
mod tests {
    use super::TIMESTAMP;

    /// Timestamp samples fit the runtime's range and use its canonical spelling.
    #[test]
    fn timestamp_samples_roundtrip() {
        for sample in TIMESTAMP {
            let timestamp: sidex::types::Timestamp = sample.parse().unwrap();
            assert_eq!(timestamp.to_string(), *sample);
        }
    }
}
