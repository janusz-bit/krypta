#!/bin/sh
# Składa grę do dist/: moduł, stronę, modele i scenariusze. Uruchom w nix-shell.
#   ./build-gry.sh [KATALOG_SCENARIUSZY] [KATALOG_WYJŚCIA]
# Zwykłe narzędzia POSIX: bez GNU `stat` i `sed -i`, więc działa też na macOS.
set -eu
cd "$(dirname "$0")"
scenarios=${1:-scenarios}
target=${2:-dist}
target=${target%/}
# Budowanie idzie obok i zastępuje poprzednie dopiero, gdy się uda: błąd w połowie nie zostawia zepsutej strony.
out="$target.budowa"

missing=''
for tool in blood wasm-opt gzip cksum; do command -v "$tool" > /dev/null || missing="$missing $tool"; done
if [ -n "$missing" ]; then
  echo "Brakuje:$missing. Uruchom w powłoce projektu: nix-shell --run './build-gry.sh'" >&2
  exit 1
fi

size() { wc -c < "$1" | tr -d ' '; }
# Skrót treści w nazwie: przeglądarka nie zmiesza starego modułu z nowym skryptem.
stamp() { cksum < "$1" | tr ' ' '-' ; }

trap 'rm -rf "$out"' EXIT
rm -rf "$out"
mkdir -p "$out/assets/models"

# Najpierw scenariusze: błąd w nich widać od razu, a nie po złożeniu modułu.
blood run krypta.client.shelf.main -- "$scenarios" "$out/scenarios"

# Owijka clanga z nixpkgs dokłada flagi, których WASM nie zna; pusta lista je wyłącza.
NIX_HARDENING_ENABLE='' blood build krypta.client.web --emit cdylib --target wasm32-unknown-unknown --opt s -o "$out/surowy.wasm"
# Tylko to, co emituje kompilator i znają wszystkie przeglądarki. SIMD jest z syntezy dźwięku.
wasm-opt -Oz --strip-debug --strip-producers --enable-simd --enable-bulk-memory --enable-bulk-memory-opt \
  --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue \
  -o "$out/client.wasm" "$out/surowy.wasm"
rm "$out/surowy.wasm"

cp -R assets/ui assets/fonts assets/ZRODLA.md "$out/assets/"
# Obrazek planszy starej gry (`dungeon.png`) i jej modele GLB zostają poza stroną.
cp assets/models/*.kmod "$out/assets/models/"
for model in assets/models/*.kmod; do
  picture="${model%.kmod}.png"
  if [ -f "$picture" ]; then cp "$picture" "$out/assets/models/"; fi
done
# Serwer gry przejmuje ten adres. Bez niego zwykły plik mówi stronie, że gra jest lokalna, i nie ma błędu 404.
echo 'Bez serwera.' > "$out/events"

wasm="client.$(stamp "$out/client.wasm").wasm"
mv "$out/client.wasm" "$out/$wasm"
style="style.$(stamp web/style.css).css"
cp web/style.css "$out/$style"
host="host.$(stamp web/host.js).js"
cp web/host.js "$out/$host"

# Postęp wczytywania liczy się w bajtach po rozpakowaniu, a te zna tylko budowanie.
bytes=$(size "$out/$wasm")
for name in board fighter wizard rogue; do
  bytes=$((bytes + $(size "$out/assets/models/$name.kmod") + $(size "$out/assets/models/$name.png")))
done
sed -e "s|\./client\.wasm|./$wasm|g" -e "s|\./style\.css|./$style|" -e "s|\./host\.js|./$host|" \
  -e "s|data-bytes=\"0\"|data-bytes=\"$bytes\"|" web/index.html > "$out/index.html"

# Serwer wysyła gotowe pliki .gz, jeśli istnieją. `-n` nie wpisuje daty, więc ten sam wsad daje ten sam plik.
find "$out" -type f \( -name '*.wasm' -o -name '*.js' -o -name '*.css' -o -name '*.html' -o -name '*.json' -o -name '*.kmod' -o -name '*.ttf' \) \
  -exec gzip -9 -n -k -f {} \;

# Program zapisuje pliki tylko dla właściciela, a stronę może czytać serwer uruchomiony przez kogoś innego.
chmod -R a+rX "$out"

first=$(size "$out/$wasm.gz")
echo "moduł:          $(size "$out/$wasm") B, po gzip $first B"
scene=0
for name in board fighter wizard rogue; do
  scene=$((scene + $(size "$out/assets/models/$name.kmod.gz") + $(size "$out/assets/models/$name.png")))
done
echo "pierwsza scena: $scene B po gzip"
echo "strona:         $(($(size "$out/index.html.gz") + $(size "$out/$style.gz") + $(size "$out/$host.gz"))) B po gzip"

rm -rf "$target"
mv "$out" "$target"
