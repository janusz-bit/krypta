# Krypta: przewodnik dla agentów

Małe drużynowe RPG w przeglądarce i silnik, w którym agent AI sam zbuduje następną grę. Trwa przepisywanie z Rust i Bevy (`crates/`, `tools/*.mjs`) na język Blood według przepisu na drużynowe RPG. Do końca przenosin GitHub Pages publikuje starą grę, więc nie ruszaj `crates/`, `Cargo.*`, `missions/`, `build-web.sh` ani istniejących plików w `assets/`, chyba że zadanie mówi inaczej.

## Najpierw przeczytaj

| Plik | Co w nim jest |
|---|---|
| `docs/architektura.md` | pakiety, granice, kto za co odpowiada, protokół |
| `docs/zasady.md` | reguły i liczby; specyfikacja rdzenia |
| `docs/projekt.md` | profil gry, kampania, cele kalibracji |
| `docs/interfejs.md` | ekrany, stany, teksty, dostępność |
| `docs/testy.md` | poziomy testów, poligon, czyli scena z każdą funkcją silnika, i nocne sprawdzenia |
| `docs/edytor.md` | edytor scenariuszy sterowany przez agenta i z przeglądarki |
| `docs/parytet.md` | co musi zostać ze starej wersji i jakich błędów nie przenosić |
| `docs/DECISIONS.md` | kierunki już rozstrzygnięte |
| `TODO.md` | praca do zrobienia i tryb pracy agentów |
| `docs/MANUAL_CHECKS.md` | to, czego agent nie sprawdzi sam |

## Standard

To oprogramowanie produkcyjne: ma być stabilne, w pełni przetestowane i gotowe do wdrożenia. Bez obejść i dróg na skróty.

- **Nie ma „na razie”.** Żadnych obejść, wyłączonych testów, połkniętych błędów ani komentarzy „do poprawy”. Jeśli czegoś nie da się zrobić porządnie w zakresie zadania, zatrzymaj się i napisz to w PR-ze.
- **Każda funkcja silnika ma test**, który pada, gdy tę funkcję zepsuć. Udowodnij to celowym zepsuciem i wypisz wynik w PR-ze.
- **Żadne wejście nie wywraca programu.** Gracz, agent, sieć, dysk i plik scenariusza dostają odmowę z powodem i z tym, co podać zamiast tego.
- **Wszystko ma granicę:** rozmiar, czas, pamięć, głębokość, liczba prób. Granica stoi w dokumencie i pilnuje jej test.
- **Ten sam wynik na każdej maszynie.** Ziarno, zegar, sieć i dysk są podstawiane. Test nie zależy od szybkości komputera; czas mierz i wypisuj, a nie sprawdzaj.
- **Wszystko, co może człowiek, może też agent.** Nowa funkcja gry albo edytora dostaje narzędzie MCP, opis i test tak samo jak przycisk.

## Umiejętności

Leżą w `.agents/skills/`, a `.claude/skills/` to dowiązania do nich. Wczytaj właściwą, zanim zaczniesz.

| Umiejętność | Kiedy |
|---|---|
| `build-game` | nowa gra, misja, miejsce, rozmowa, starcie; wyważanie |
| `engine-feature` | nowy albo zmieniony typ w rdzeniu i wszystko, co z niego wynika |
| `testing` | pisanie i sprawdzanie testów, test niestabilny albo wolny |
| `review-change` | ocena zmiany przed scaleniem |

## Blood

Języka nie ma w twojej pamięci albo jest nieaktualny. Zanim napiszesz kod, przeczytaj skill dołączony do kompilatora: `~/.blood/toolchains/v0.0.22/share/skill/SKILL.md` i pliki w katalogu references obok (w powłoce Nix katalog `share/skill` leży przy pliku, na który wskazuje `readlink -f "$(command -v blood)"`). To samo jest w sieci: <https://github.com/anomalyco/blood/tree/v0.0.22/skills/blood>.

```sh
blood guide list                 # tematy: language, ownership, effects, ffi, testing, perf...
blood map --sig 'std.text.*'     # sygnatury modułu
blood show --docs std.Vec.get    # jedna definicja
```

Wersję przypina `workspace.blood`.

Pułapki, które już kosztowały czas:

- Widoku stałej (`view T` z `const`) nie da się zwrócić z funkcji. Małe tabele zwracaj przez wartość, a teksty osobną funkcją z `match` (wzór: `core/catalog.blood`).
- `move`, `in`, `is`, `region` to słowa kluczowe. Domknięcia nie wchodzą do zmiennych ani pól.
- Domyślny `blood build` optymalizuje, a `blood test` nie. Pętle na 200 gier mierz z `--release`.
- W powłoce Nix musi być ustawione `BLOOD_CC` (robi to `shell.nix`); pliku kompilatora nie wolno łatać.
- `run`, `test` i `build` sprawdzają tylko osiągalny kod. Przed PR-em zawsze `blood check`.
- Jeden test ma limit 30 s, a CI jest 2-3 razy wolniejsze od zwykłego komputera. Rozbij każdy, który `blood test --slowest 10` pokazuje powyżej 8 s.
- `omit_empty` w `@std.Json` działa tylko dla `Option`, `str`, `Vec` i `Map`. Enum z `tag` nie może być rekurencyjny.
- Warstwa ze stanem z obcego pakietu, która woła usługę systemu, kończy się błędem `unsigned_dep` bez miejsca. Przenieś wywołania systemu do wolnych funkcji.
- `u16`-`u64` w `bind.Pack` to liczby zmiennej długości: tablic nie da się oglądać wprost w pliku.
- WASM: `blood build PAKIET --emit cdylib --target wasm32-unknown-unknown --opt s`, potem `wasm-opt -Os` z flagami funkcji.

## Komendy

```sh
nix-shell                                   # Blood, clang, wasm-ld, wasm-opt
blood pkg fetch                             # raz, gdy w repozytorium jest package.lock
blood test                                  # pętla robocza; -k TEKST zawęża
blood check && blood lint && blood test     # bramka przed PR-em, to samo robi CI
./build-gry.sh testy/misja && node testy/gra.mjs --gotowe dist   # gra w Chromium, po zmianie w client/, hud/, desk/, stage/, web/
node testy/mcp.mjs                          # serwer na prawdziwym gnieździe, po zmianie w server/
node testy/dokumenty.mjs                    # odnośniki, umiejętności i TODO, po zmianie dokumentów
```

Na tej maszynie `blood` działa też bez `nix-shell` i sam przełącza się na przypiętą wersję.

## Jak pracujemy

- **Jeden wątek, jedno drzewo robocze, jedna gałąź, jeden PR.** Nie commituj w głównym katalogu repozytorium i nie używaj `git stash`.
- **Zostań w swoim zakresie** z `TODO.md`. Obok pracują inni agenci.
- **Najpierw test, który nie przechodzi.** Test woła kod tak jak jego użytkownik i sprawdza wynik, który ten zobaczy. W PR-ze napisz, co sprawdziłeś, a czego nie i dlaczego.
- **Zmiana widoczna na ekranie** wymaga zrzutów przy 1440, 1024, 768 i 390 px. Chromium jest w systemie.
- **Zasady i dokumenty idą razem.** Gdy zmieniasz regułę, popraw `docs/zasady.md` w tym samym PR-ze.
- **Zrobione znaczy scalone.** Scalamy przez squash sprawdzony commit (`--match-head-commit`). W trybie równoległym scala tylko orkiestrator.
- W opisie PR-a: `Implements TODO: <dokładny tytuł>`. W trybie równoległym nie edytuj `TODO.md` ani `docs/MANUAL_CHECKS.md`; potwierdzone w kodzie usterki P0/P1 spoza zakresu wpisz pod `## Follow-up TODO Proposals`.
- Nigdy bez wyraźnej prośby: ręczne uruchamianie publikacji (`pages.yml`), wydania, zmiana ustawień repozytorium.

## Język i styl

- Po polsku, ze wszystkimi polskimi znakami: komentarze, nazwy testów, dokumenty, commity, PR-y, teksty gry. Po angielsku: identyfikatory, klucze JSON i nazwy plików.
- Nazwy w Blood według `blood guide naming`: ścieżka jest pierwszym słowem, bez powtórzeń.
- Komentarz mówi, dlaczego, a nie co. Bez kodu na zapas i bez warstw zgodności: starą drogę usuń.
- Teksty dla gracza są krótkie. Etykiety, komunikaty i powody z `docs/interfejs.md` przepisuj dosłownie.
