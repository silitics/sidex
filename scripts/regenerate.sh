#!/usr/bin/env bash
#
# Regenerates all checked-in Rust code from its schemas.
set -euo pipefail

cd "$(dirname "$0")/.."
root=$PWD
cargo build --locked -p sidex-cli --bin sidex

# Usage: generate BUNDLE_DIR CRATE
generate() {
    (cd "$1" && "$root/target/debug/sidex" generate rust "$root/crates/$2/src/generated")
}

generate lib/meta sidex-ir
for plugin in api json py rust validate; do
    generate "crates/sidex-core/lib/$plugin" "sidex-attrs-$plugin"
done
generate crates/sidex-types-json-schema/lib/json-schema sidex-types-json-schema
generate crates/sidex-types-openapi/lib/openapi sidex-types-openapi

cargo +nightly-2026-07-14 fmt --all
