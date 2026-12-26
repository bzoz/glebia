#!/usr/bin/env bash
# Buduje wersje do przegladarki w target/web. Potrzebuje celu wasm32-unknown-unknown
# i wasm-bindgen w wersji z Cargo.lock.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/target/narzedzia/bin:$PATH"
cargo build --release --locked --bin glebia --target wasm32-unknown-unknown
rm -rf target/web
wasm-bindgen --target web --no-typescript --out-dir target/web target/wasm32-unknown-unknown/release/glebia.wasm
cp web/* target/web/
cp assets/font/OFL.txt target/web/LICENCJA-CZCIONKI.txt
ls -l target/web
