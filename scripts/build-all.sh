#!/usr/bin/env bash
# Cross-compile for Windows from macOS using mingw-w64
# Prerequisites: brew install mingw-w64
#                rustup target add x86_64-pc-windows-gnu

set -euo pipefail

echo "==> Building macOS release (native)..."
cargo build --release

echo "==> Building Windows release (cross-compile)..."
# Requires: rustup target add x86_64-pc-windows-gnu
# Requires: brew install mingw-w64
cargo build --release --target x86_64-pc-windows-gnu

echo ""
echo "Build outputs:"
echo "  macOS:   target/release/threemf2stl"
echo "  Windows: target/x86_64-pc-windows-gnu/release/threemf2stl.exe"
