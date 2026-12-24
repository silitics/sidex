//! Recognition of the types defined by `::core::builtins`.

use crate::Def;
use crate::Ir;

/// Declares [`Builtin`] together with its name in `::core::builtins`.
macro_rules! builtins {
    ($($(#[$attr:meta])* $variant:ident = $name:literal),* $(,)?) => {
        /// A type defined by the schema `::core::builtins`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Builtin {
            $($(#[$attr])* $variant,)*
        }

        impl Builtin {
            /// The builtin with the given definition name.
            fn from_name(name: &str) -> Option<Self> {
                match name {
                    $($name => Some(Self::$variant),)*
                    _ => None,
                }
            }
        }
    };
}

builtins! {
    /// A sequence of Unicode code points.
    String = "string",
    /// A sequence of bytes.
    Bytes = "bytes",
    /// An 8-bit signed integer.
    I8 = "i8",
    /// A 16-bit signed integer.
    I16 = "i16",
    /// A 32-bit signed integer.
    I32 = "i32",
    /// A 64-bit signed integer.
    I64 = "i64",
    /// An 8-bit unsigned integer.
    U8 = "u8",
    /// A 16-bit unsigned integer.
    U16 = "u16",
    /// A 32-bit unsigned integer.
    U32 = "u32",
    /// A 64-bit unsigned integer.
    U64 = "u64",
    /// An unsigned integer of target-specific width for indexing sequences.
    Idx = "idx",
    /// A 32-bit floating-point number.
    F32 = "f32",
    /// A 64-bit floating-point number.
    F64 = "f64",
    /// A boolean.
    Bool = "bool",
    /// A universally unique identifier.
    Uuid = "uuid",
    /// An instant in time with nanosecond precision.
    Timestamp = "timestamp",
    /// A date in the Gregorian calendar.
    Date = "date",
    /// A JSON value.
    Json = "json",
    /// A sequence with one type argument.
    Sequence = "Sequence",
    /// A map with a key and a value type argument.
    Map = "Map",
}

impl Builtin {
    /// Whether values of the builtin can be the keys of maps, which are strings in JSON.
    pub fn is_map_key(self) -> bool {
        match self {
            Self::F32 | Self::F64 => false,
            Self::String | Self::Uuid | Self::Timestamp | Self::Date => true,
            _ => self.is_number(),
        }
    }

    /// Whether the builtin is an integer or floating-point type.
    pub fn is_number(self) -> bool {
        matches!(
            self,
            Self::I8
                | Self::I16
                | Self::I32
                | Self::I64
                | Self::U8
                | Self::U16
                | Self::U32
                | Self::U64
                | Self::Idx
                | Self::F32
                | Self::F64
        )
    }
}

impl Ir {
    /// The builtin that `def` defines, or `None` for any other definition.
    pub fn builtin(&self, def: &Def) -> Option<Builtin> {
        let path = self.def_path(def);
        if path.bundle == "core" && path.schema == "builtins" {
            Builtin::from_name(path.def)
        } else {
            None
        }
    }
}
