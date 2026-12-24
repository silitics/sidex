//! Bundles that are part of the compiler.
//!
//! These are the standard library and the attribute schemas of the plugins, which every
//! program contains. They are in the directory `lib` of this crate.

/// A bundle that is part of the compiler.
pub(crate) struct BuiltinBundle {
    /// The text of the manifest.
    pub(crate) manifest: &'static str,
    /// The names and texts of the schemas.
    pub(crate) schemas: &'static [(&'static str, &'static str)],
}

macro_rules! builtin_bundle {
    ($dir:literal, [$($schema:literal),*]) => {
        BuiltinBundle {
            manifest: include_str!(concat!("../lib/", $dir, "/sidex.toml")),
            schemas: &[$((
                $schema,
                include_str!(concat!("../lib/", $dir, "/schemas/", $schema, ".sidex")),
            )),*],
        }
    };
}

/// The name of the standard library.
pub(crate) const STD_BUNDLE_NAME: &str = "core";

/// The bundles that are part of the compiler, starting with the standard library.
pub(crate) const BUILTIN_BUNDLES: &[BuiltinBundle] = &[
    builtin_bundle!("core", ["attrs", "builtins"]),
    builtin_bundle!("py", ["attrs"]),
    builtin_bundle!("json", ["attrs"]),
    builtin_bundle!("rust", ["attrs"]),
    builtin_bundle!("validate", ["attrs"]),
    builtin_bundle!("api", ["attrs"]),
    builtin_bundle!("rpc_attrs", ["attrs"]),
];
