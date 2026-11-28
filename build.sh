#!/bin/sh
# Build the game core to WebAssembly and put it next to the page (profile "web": fully optimised;
# bulk memory and SIMD on, which every current browser has).
set -e
cd "$(dirname "$0")/core"
RUSTFLAGS="-C target-feature=+bulk-memory,+simd128" cargo build --profile web --target wasm32-unknown-unknown --lib
cp target/wasm32-unknown-unknown/web/wacore.wasm ../web/wacore.wasm
echo "web/wacore.wasm: $(wc -c < ../web/wacore.wasm) bytes"
