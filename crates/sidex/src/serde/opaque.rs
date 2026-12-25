//! Serde types used as Sidex types.

use std::borrow::Cow;
use std::fmt;
use std::ops::Deref;
use std::ops::DerefMut;

use ::serde::Deserialize;
use ::serde::Deserializer;
use ::serde::Serialize;
use ::serde::Serializer;
use ::serde::de::DeserializeOwned;

use super::deserializer::ValueDeserializer;
use crate::Decode;
use crate::DecodeError;
use crate::Decoder;
use crate::Encode;
use crate::Shape;
use crate::Shaped;
use crate::View;
use crate::formats::json::text::DeserializeValue;
use crate::shape::OpaqueShape;
use crate::shape::ShapeKind;

/// Serde type used as a Sidex type.
///
/// The wrapped value is represented as Serde serializes it with
/// [`serde_json`](https://docs.rs/serde_json). Its shape is opaque.
///
/// # Panics
///
/// Encoding panics if the wrapped value cannot be serialized as JSON, for
/// instance, because a map has non-string keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Serde<T>(pub T);

impl<T> Serde<T> {
    /// Returns the wrapped value.
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> Deref for Serde<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for Serde<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

impl<T> From<T> for Serde<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}

impl<T: fmt::Display> fmt::Display for Serde<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<T> Shaped for Serde<T> {
    const SHAPE: &'static Shape = &Shape::new(
        "::sidex::serde::Serde",
        ShapeKind::Opaque(OpaqueShape::new()),
    );
}

impl<T: Serialize> Encode for Serde<T> {
    fn encode(&self) -> View<'_> {
        encode_serde(&self.0)
    }
}

impl<T: DeserializeOwned> Decode for Serde<T> {
    fn decode(decoder: &mut dyn Decoder) -> Result<Self, DecodeError> {
        decode_serde(decoder).map(Self)
    }
}

impl<T: Serialize> Serialize for Serde<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Serde<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self)
    }
}

/// Implements [`Shaped`], [`Encode`], and [`Decode`] for a Serde type.
///
/// Like with [`Serde`], values are represented as Serde serializes them with
/// [`serde_json`](https://docs.rs/serde_json), and the shape is opaque, with
/// a path made of the module path and the name of the type. Use this for the
/// Rust types of opaque types, so that their values need no wrapper.
///
/// ```
/// use serde::Deserialize;
/// use serde::Serialize;
///
/// /// Reading of a sensor, either a number or a fault description.
/// #[derive(Debug, PartialEq, Serialize, Deserialize)]
/// #[serde(untagged)]
/// enum Reading {
///     Value(f64),
///     Fault(String),
/// }
///
/// sidex::serde::impl_opaque!(Reading);
///
/// let text = sidex::formats::json::to_string(&Reading::Value(1.5)).unwrap();
/// assert_eq!(text, "1.5");
/// let reading: Reading = sidex::formats::json::from_str(r#""overheated""#).unwrap();
/// assert_eq!(reading, Reading::Fault("overheated".to_owned()));
/// ```
///
/// # Panics
///
/// Encoding panics if a value cannot be serialized as JSON, for instance,
/// because a map has non-string keys.
#[doc(inline)]
pub use crate::__impl_serde_opaque as impl_opaque;

/// Implementation of [`impl_opaque`].
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_serde_opaque {
    ($ty:ty) => {
        impl $crate::Shaped for $ty {
            const SHAPE: &'static $crate::Shape = &$crate::Shape::new(
                ::std::concat!("::", ::std::module_path!(), "::", ::std::stringify!($ty)),
                $crate::shape::ShapeKind::Opaque($crate::shape::OpaqueShape::new()),
            );
        }

        impl $crate::Encode for $ty {
            fn encode(&self) -> $crate::View<'_> {
                $crate::serde::encode_serde(self)
            }
        }

        impl $crate::Decode for $ty {
            fn decode(
                decoder: &mut dyn $crate::Decoder,
            ) -> ::std::result::Result<Self, $crate::DecodeError> {
                $crate::serde::decode_serde(decoder)
            }
        }
    };
}

/// Encodes a Serde value as Serde serializes it with `serde_json`.
#[doc(hidden)]
pub fn encode_serde<T: Serialize + ?Sized>(value: &T) -> View<'static> {
    let value = serde_json::to_value(value)
        .and_then(DeserializeValue::deserialize)
        .unwrap_or_else(|error| panic!("cannot serialize value as JSON: {error}"));
    View::Json(Cow::Owned(value.0))
}

/// Decodes a Serde value from its `serde_json` representation.
#[doc(hidden)]
pub fn decode_serde<T: DeserializeOwned>(decoder: &mut dyn Decoder) -> Result<T, DecodeError> {
    let value = decoder.json()?;
    T::deserialize(ValueDeserializer(&value)).map_err(DecodeError::new)
}
