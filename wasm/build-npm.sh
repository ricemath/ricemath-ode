#!/usr/bin/env bash
# Fills the npm package folder wasm/js/: the wasm32-unknown-unknown module as wasm/js/ode.wasm and the
# licence files of the repository root. The copied files are git-ignored. Publishes nothing.
set -euo pipefail
cd "$(dirname "$0")/.."
TARGET=wasm32-unknown-unknown
cargo build --locked --release --target "$TARGET" --manifest-path wasm/Cargo.toml
cp "target/$TARGET/release/ricemath_ode_wasm.wasm" wasm/js/ode.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/ode.wasm and the licence files are in wasm/js/"
