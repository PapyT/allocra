#!/bin/sh
set -eu
cd /root/allocra
base=/root/stellar-viability-dec20
export RUSTUP_HOME=$base/.rustup CARGO_HOME=$base/.cargo PATH=$base/.cargo/bin:$PATH CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=$base/lab/target
lib=$base/cli-linux/compat/usr/lib/x86_64-linux-gnu
stellar() { "$lib/ld-linux-x86-64.so.2" --library-path "$lib" "$base/cli-linux/stellar" --config-dir "$base/cli-linux/config" "$@"; }
stellar contract build --package allocra-vault --locked
cp "$CARGO_TARGET_DIR/wasm32v1-none/release/allocra_vault.wasm" artifacts/vault.wasm
stellar contract build --package allocra-router --locked
cp "$CARGO_TARGET_DIR/wasm32v1-none/release/allocra_router.wasm" artifacts/router.wasm
sha256sum artifacts/*.wasm
