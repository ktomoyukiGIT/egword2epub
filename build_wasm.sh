#!/bin/bash
# 変換の本体を WebAssembly にして app/pkg/ に置く
set -euo pipefail
cd "$(dirname "$0")"
if ! command -v wasm-bindgen >/dev/null 2>&1; then
  echo "wasm-bindgen がありません。次の一行をターミナルで実行してから、もう一度どうぞ："
  echo "  cargo install wasm-bindgen-cli --version 0.2.100"
  exit 1
fi
if rustup target list --installed 2>/dev/null | grep -q wasm32-unknown-unknown; then
  cargo build -p egword_wasm --profile wasm-release --target wasm32-unknown-unknown
else
  # wasm32 の標準ライブラリがないときは入れる。
  # 前は -Z build-std でソースから作っていたが、それには rust-src が要るため、ここでは入れない
  echo "wasm32 の標準ライブラリを入れています…"
  rustup target add wasm32-unknown-unknown
  cargo build -p egword_wasm --profile wasm-release --target wasm32-unknown-unknown
fi
wasm-bindgen --target web --out-dir app/pkg target/wasm32-unknown-unknown/wasm-release/egword_wasm.wasm
ls -la app/pkg
