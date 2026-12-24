//! Tests for the types of opaque definitions.

use sidex_gen_ts::TsGenerator;
use sidex_gen_ts::config::Config;
use sidex_gen_ts::config::OpaqueLowering;

/// Opaque types are nominal types over their JSON types. Those that accept any value are
/// `unknown` because a nominal type would keep TypeScript from narrowing them.
///
/// The setting `opaque_lowering` makes no difference.
#[test]
fn opaque_types() {
    for opaque_lowering in [OpaqueLowering::Native, OpaqueLowering::Json] {
        let config = Config {
            opaque_lowering,
            ..Config::default()
        };
        let files = sidex_testing::compile_dir("tests/fixtures")
            .generate(&TsGenerator::new(), &config)
            .unwrap();
        let code = &files["data.ts"];
        for expected in [
            "export type Uuid = unknown",
            "export type Email = __sidex_types.Nominal<(string),",
            "export type NullableTimestamp = __sidex_types.Nominal<(null | string),",
            "export type Anything = unknown",
        ] {
            assert!(
                code.contains(expected),
                "`{expected}` is missing in:\n{code}"
            );
        }
    }
}
