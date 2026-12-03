#!/usr/bin/env bash
set -euo pipefail

# Cloudflare Pages production build script for Rust + WebAssembly + WebGPU.
# Free-tier compatible, no secrets required.

WASM_BINDGEN_VERSION="0.2.130"
BINARYEN_VERSION="version_133"

export PATH="$HOME/.cargo/bin:$PATH"

# 1. Install Rustup + wasm32 target if missing in the CI build container
if ! command -v cargo >/dev/null 2>&1; then
  echo "Installing rustup (minimal profile + wasm32-unknown-unknown)..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --default-toolchain stable --target wasm32-unknown-unknown --profile minimal
  export PATH="$HOME/.cargo/bin:$PATH"
else
  rustup target add wasm32-unknown-unknown
fi

# 2. Install matching wasm-bindgen-cli (prebuilt Linux binary, fallback to cargo install)
if ! command -v wasm-bindgen >/dev/null 2>&1 || [ "$(wasm-bindgen --version | awk '{print $2}')" != "$WASM_BINDGEN_VERSION" ]; then
  echo "Installing wasm-bindgen-cli $WASM_BINDGEN_VERSION..."
  WB_URL="https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${WASM_BINDGEN_VERSION}/wasm-bindgen-${WASM_BINDGEN_VERSION}-x86_64-unknown-linux-musl.tar.gz"
  TMP_WB="$(mktemp -d)"
  if curl -fsSL "$WB_URL" | tar -xz -C "$TMP_WB"; then
    mkdir -p "$HOME/.cargo/bin"
    cp "$TMP_WB/wasm-bindgen-${WASM_BINDGEN_VERSION}-x86_64-unknown-linux-musl/wasm-bindgen" "$HOME/.cargo/bin/wasm-bindgen"
    chmod +x "$HOME/.cargo/bin/wasm-bindgen"
  else
    cargo install wasm-bindgen-cli --version "$WASM_BINDGEN_VERSION" --locked
  fi
  rm -rf "$TMP_WB"
fi

# 3. Compile Rust to optimized WebAssembly
echo "Building sarjin-portfolio for wasm32-unknown-unknown (release)..."
cargo build --target wasm32-unknown-unknown --release

# 4. Generate stripped ES module bindings in web/pkg
rm -rf web/pkg
wasm-bindgen \
  --target web \
  --remove-name-section \
  --remove-producers-section \
  --out-dir web/pkg \
  --out-name sarjin_portfolio \
  target/wasm32-unknown-unknown/release/sarjin-portfolio.wasm

# Remove TypeScript declaration artifacts from production web/pkg
rm -f web/pkg/*.d.ts

# 5. Optimize WASM binary with Binaryen wasm-opt -Oz
if ! command -v wasm-opt >/dev/null 2>&1; then
  echo "Fetching Binaryen wasm-opt ($BINARYEN_VERSION)..."
  BIN_URL="https://github.com/WebAssembly/binaryen/releases/download/${BINARYEN_VERSION}/binaryen-${BINARYEN_VERSION}-x86_64-linux.tar.gz"
  TMP_BIN="$(mktemp -d)"
  if curl -fsSL "$BIN_URL" | tar -xz -C "$TMP_BIN"; then
    mkdir -p "$HOME/.cargo/bin"
    find "$TMP_BIN" -name wasm-opt -type f -exec cp {} "$HOME/.cargo/bin/wasm-opt" \;
    chmod +x "$HOME/.cargo/bin/wasm-opt" || true
  fi
  rm -rf "$TMP_BIN"
fi

if command -v wasm-opt >/dev/null 2>&1; then
  echo "Running wasm-opt -Oz..."
  wasm-opt -Oz \
    --enable-bulk-memory \
    --enable-nontrapping-float-to-int \
    --enable-sign-ext \
    --enable-mutable-globals \
    web/pkg/sarjin_portfolio_bg.wasm \
    -o web/pkg/sarjin_portfolio_bg.wasm
fi

ls -lh web/ web/pkg/
