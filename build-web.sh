#!/usr/bin/env bash
# Buduje klienta do katalogu dist/. Uruchom w nix-shell.
#   ./build-web.sh         wersja do wydania: mały plik, długa kompilacja
#   ./build-web.sh --fast  wersja robocza: duży plik, krótka kompilacja
set -euo pipefail
cd "$(dirname "$0")"

profile=web
[ "${1:-}" = --fast ] && profile=release

cargo build -p krypta-client --target wasm32-unknown-unknown --profile "$profile"

rm -rf dist
mkdir -p dist
wasm-bindgen --target web --no-typescript --out-dir dist --out-name krypta \
  "target/wasm32-unknown-unknown/$profile/krypta-client.wasm"
if [ "$profile" = web ]; then
  # Tylko to, co emituje rustc i znają wszystkie przeglądarki. Z --all-features plik się nie uruchamia.
  wasm-opt -Os --enable-bulk-memory --enable-bulk-memory-opt --enable-nontrapping-float-to-int --enable-sign-ext \
    --enable-mutable-globals --enable-reference-types --enable-multivalue \
    -o dist/krypta_bg.wasm dist/krypta_bg.wasm
fi
cp -r assets dist/assets
sed "s/%WASM_BYTES%/$(stat -c %s dist/krypta_bg.wasm)/" crates/client/index.html > dist/index.html
# Serwer wysyła gotowe pliki .gz, jeśli istnieją.
gzip -9 -k -f dist/krypta_bg.wasm dist/krypta.js
du -h dist/krypta_bg.wasm dist/krypta_bg.wasm.gz
