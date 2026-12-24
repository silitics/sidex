#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

rm -rf generated/json-schema/*
cargo run --locked -p sidex-cli --bin sidex -- generate json-schema generated/json-schema
