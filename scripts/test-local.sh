#!/bin/sh
set -eu
cd /root/allocra
base=/root/stellar-viability-dec20
export RUSTUP_HOME=$base/.rustup CARGO_HOME=$base/.cargo PATH=$base/.cargo/bin:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=$base/lab/host-target
cargo test --locked -p allocra-integration -- --nocapture --test-threads=1
