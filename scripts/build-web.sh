#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~"
cargo build --locked --release --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section \
    --out-dir docs/engine --out-name deckapod \
    "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/deckapod.wasm"
node scripts/licenses.mjs
