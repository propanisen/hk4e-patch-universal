#!/usr/bin/env bash
# Reproducible release build of ext.dll.
# Same source + same toolchain (rust-toolchain.toml, Cargo.lock, Debian 13 mingw-w64)
# => byte-identical output. Compare dist/SHA256SUMS with the GitHub release.
# The toolchain must live in /opt/rust (RUSTUP_HOME=/opt/rust/rustup,
# CARGO_HOME=/opt/rust/cargo): GNU ld orders the import table by input file
# path, so a different install location changes the output.
set -euo pipefail
if [[ "${RUSTUP_HOME:-}" != /opt/rust/rustup || "${CARGO_HOME:-}" != /opt/rust/cargo ]]; then
  echo "warning: RUSTUP_HOME/CARGO_HOME are not /opt/rust/{rustup,cargo}; output will not match releases" >&2
fi
cd "$(dirname "$0")"
TARGET=x86_64-pc-windows-gnu
CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export SOURCE_DATE_EPOCH="$(git log -1 --format=%ct 2>/dev/null || echo 0)"
export RUSTFLAGS="--remap-path-prefix=$PWD=/build --remap-path-prefix=$CARGO_HOME=/cargo -C link-arg=-Wl,--no-insert-timestamp"
cargo build --locked --release --target "$TARGET"
mkdir -p dist
cp "target/$TARGET/release/ext.dll" dist/ext.dll
( cd dist && sha256sum ext.dll > SHA256SUMS && cat SHA256SUMS )
