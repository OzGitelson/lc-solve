#!/bin/sh
set -eu
cd "$(dirname "$0")"
command -v cargo >/dev/null || { echo "Install stable Rust from https://rustup.rs and retry." >&2; exit 1; }
cargo install --locked --path .
echo "Run lc-solve --help to get started."
