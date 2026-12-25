//! Interoperability with Serde.
//!
//! Sidex types and Serde types can be nested in each other:
//!
//! - [`serialize`] and [`deserialize`] use the JSON representation of a Sidex type with
//!   any Serde serializer or deserializer. Together, they work with `#[serde(with =
//!   "sidex::serde")]` for fields of Sidex types in Serde types. Sidex generates
//!   `Serialize` and `Deserialize` implementations with them and this crate's types
//!   implement both traits.
//! - [`Serde`] wraps a Serde type for use in Sidex types, for instance, as the Rust type
//!   of an opaque type.
//!
//! Deserialization uses the shape of a type as a hint for the deserializer,
//! so that formats representing everything as strings, like query strings, can
//! parse booleans and integers. Variants, opaque types, and floats, which can also be
//! strings, require self-describing formats.

use std::hash::Hash;

use ::serde::Deserialize;
use ::serde::Deserializer;
use ::serde::Serialize;
use ::serde::Serializer;
use ::serde::de::DeserializeSeed;
use ::serde::de::Error as _;
use ::serde::ser::Error as _;

use self::guided::Guided;
pub use self::opaque::Serde;
#[doc(hidden)]
pub use self::opaque::decode_serde;
#[doc(hidden)]
pub use self::opaque::encode_serde;
pub use self::opaque::impl_opaque;
use crate::Decode;
use crate::Encode;
use crate::Shaped;
use crate::formats::json;
use crate::formats::serialize;
use crate::formats::serialize::SerializeView;
use crate::formats::serialize::Syntax;
use crate::types::Bytes;
use crate::types::Date;
use crate::types::JsonValue;
use crate::types::Map;
use crate::types::Seq;
use crate::types::Str;
use crate::types::Timestamp;
use crate::types::Uuid;

mod deserializer;
mod guided;
mod opaque;

/// Serializes `value` in its JSON representation.
pub fn serialize<T: Encode + ?Sized, S: Serializer>(
    value: &T,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut serializer = Some(serializer);
    let mut failure = None;
    let result = serialize::encode(value, Syntax::Json, |view: &SerializeView<'_, '_>| {
        let serializer = serializer.take().ok_or("value serialized twice")?;
        view.serialize(serializer).map_err(|error| {
            failure = Some(error);
            "serialization failed"
        })
    });
    match (result, failure) {
        (_, Some(error)) => Err(error),
        (Ok(ok), None) => Ok(ok),
        (Err(error), None) => Err(S::Error::custom(error)),
    }
}

/// Deserializes a value from its JSON representation.
pub fn deserialize<'de, T: Shaped + Decode, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    let value = Guided(T::SHAPE).deserialize(deserializer)?;
    json::from_value(&value).map_err(D::Error::custom)
}

/// Implements Serde's traits with the JSON representation.
macro_rules! impl_serde {
    ($([$($params:tt)*] $ty:ty,)*) => {
        $(
            impl<$($params)*> Serialize for $ty {
                fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    serialize(self, serializer)
                }
            }

            impl<'de, $($params)*> Deserialize<'de> for $ty {
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    deserialize(deserializer)
                }
            }
        )*
    };
}

impl_serde! {
    [] JsonValue,
    [] Str,
    [] Bytes,
    [] Uuid,
    [] Timestamp,
    [] Date,
    [T: Shaped + Encode + Decode] Seq<T>,
    [K: Shaped + Encode + Decode + Eq + Hash, V: Shaped + Encode + Decode] Map<K, V>,
}
