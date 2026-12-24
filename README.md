# Krypta

Taktyczna gra turowa w przeglądarce, na zasadach SRD 5.2.1. Całość jest w Rust, grafika w Bevy (WebAssembly, WebGL2).
Agent AI widzi ten sam stół co gracz: może grać, prowadzić wrogów, pisać misje i zmieniać je w trakcie.

**[Zagraj w przeglądarce](https://janusz-bit.github.io/krypta/)** (bez agenta; do gry z agentem uruchom serwer u siebie)

![Walka w krypcie](docs/walka.png)

## Uruchomienie

```sh
nix-shell                                 # Rust, wasm-bindgen, wasm-opt
./build-web.sh                            # klient do dist/ (--fast: szybciej, ale większy plik)
cargo run --release -p krypta-server      # http://localhost:8787
```

Zasady liczą obie strony, więc po zmianie w `crates/core` zbuduj na nowo klienta i serwer.

Katalog `dist/` działa też bez serwera, na dowolnym statycznym hostingu, ale wtedy bez agenta.
Tak działa GitHub Pages: każdy push do `main` uruchamia testy, buduje grę i ją publikuje.

## Agent

```sh
claude mcp add --transport http krypta http://localhost:8787/mcp
```

Przykładowe polecenia:

- „Napisz misję o zalanej krypcie, wyważ ją i uruchom.”
- „Zagraj Ilsą i Branem do końca.”
- „Bądź mistrzem gry: czekaj na moje ruchy, komentuj i wezwij posiłki, gdy pójdzie mi za łatwo.”

| Narzędzie | Do czego |
|---|---|
| `get_state`, `act` | mapa z dozwolonymi czynnościami i wykonanie jednej z nich |
| `mission_guide`, `check_mission`, `save_mission`, `start_mission`, `list_missions` | pisanie misji przed grą; kontrola rozgrywa 200 gier botami |
| `direct` | zmiany w trakcie: dialog, posiłki w ramach budżetu i poza wzrokiem drużyny, cele |
| `control_enemies` | wrogami gra agent albo wbudowany bot |
| `wait_for_change` | czekanie na ruch gracza |

Serwer słucha tylko na `127.0.0.1` i odrzuca żądania z obcych stron. Port zmienia `KRYPTA_PORT`.

## Sterowanie

Klik: ruch, atak lub cel czaru (na dotyku pierwsze dotknięcie pokazuje skutek, drugie zatwierdza).
Przeciąganie obraca kamerę, prawy przycisk przesuwa, kółko przybliża.
`1`-`6` czynności, `Spacja` koniec tury lub dalej, `Esc` anuluj, `WASD` przesuwanie, `Q`/`E` obrót.

## Budowa

- `crates/core`: zasady, boty i kontrola misji. Bez grafiki, sieci i zegara. Misja, ziarno i lista komend dają zawsze ten sam stan.
- `crates/server`: stół wspólny dla przeglądarek (WebSocket) i agentów (MCP).
- `crates/client`: Bevy. Pokazuje stan i wysyła komendy, zasad nie zna.
- `missions/*.json`: misje. Schemat to typy w `crates/core/src/mission.rs`.
- `tools/assets.mjs`: jednorazowe przygotowanie modeli (Node); do budowania gry niepotrzebne.

Testy: `cargo test`.

## Licencje

Kod i misje: [MIT](LICENSE). Zasoby mają własne licencje: [assets/ZRODLA.md](assets/ZRODLA.md).

This work includes material from the System Reference Document 5.2.1 (“SRD 5.2.1”) by Wizards of the Coast LLC,
available at https://www.dndbeyond.com/srd. The SRD 5.2.1 is licensed under the Creative Commons Attribution 4.0
International License, available at https://creativecommons.org/licenses/by/4.0/legalcode.
