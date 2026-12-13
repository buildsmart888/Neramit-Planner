#!/usr/bin/env bash
set -euo pipefail

# Ensure Rust + wasm32-unknown-unknown target
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
  export PATH="$HOME/.cargo/bin:$PATH"
fi
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
rustup target add wasm32-unknown-unknown

# Ensure Trunk CLI
if ! command -v trunk >/dev/null 2>&1; then
  mkdir -p "$HOME/.local/bin"
  curl -sSL https://github.com/trunk-rs/trunk/releases/download/v0.21.14/trunk-x86_64-unknown-linux-gnu.tar.gz \
    | tar -xz -C "$HOME/.local/bin"
fi

# Build release WebAssembly + PWA bundle into ./dist
trunk build --release
