# Do zrobienia

Przepisanie Krypty z Rust i Bevy na Blood jako małego drużynowego RPG, a potem edytor, w którym agent AI sam zbuduje grę. Oprogramowanie ma być produkcyjne: standard jest w `AGENTS.md`. Pozycje z `## Backlog` wykonuje cykliczny `$todo-orchestrator`, aż lista będzie pusta.
Dokumenty z `docs/` są specyfikacją: pozycja mówi, co i w jakim zakresie, a szczegóły są tam.

## Rules for AI agents

- **Tryb:** równoległy, `maxConcurrent = 3`, pełny backlog. Wykonawca **nie edytuje** `TODO.md` ani `docs/MANUAL_CHECKS.md`. W opisie PR-a pisze `Implements TODO: <dokładny tytuł>`.
- **Kolejność:** od góry. Pozycja z `**Requires:**` czeka, aż wymienione pozycje będą scalone. Równolegle idą tylko pozycje o rozłącznym `**Scope:**`.
- **Nowe wpisy w trakcie:** tylko potwierdzone w kodzie usterki **P0/P1** (awaria, utrata danych, rozjazd stanu, bezpieczeństwo, zepsute budowanie albo CI), ze `**Scope:**`, `plik:wiersz`, warunkiem ukończenia i testem. Bez upiększeń, refaktorów i pomysłów na przyszłość. Najpierw sprawdź, czy wpis już jest.
- **Decyzje:** przeczytaj `docs/DECISIONS.md`. Nie wracaj do porzuconych kierunków.
- **Tylko praca dla agenta:** urządzenia, ludzie i ocena słuchem trafiają do `docs/MANUAL_CHECKS.md`.
- **Umiejętności:** `.agents/skills/` (lista w `AGENTS.md`). Wykonawca czyta `testing` zawsze, a `engine-feature` przy każdej zmianie typów w `core/`; recenzent czyta `review-change`.
- **Zrobione** znaczy: bramka `blood check && blood lint && blood test` przechodzi lokalnie i w CI, recenzja innej rodziny modeli nie ma otwartych uwag P0/P1, PR jest scalony.
- **`**Model:**`** to zalecenie z `model-routing`. Gdy limit się skończy, użyj zastępcy z tej matrycy.

## Backlog

- **Klient WASM: odtwarzanie zdarzeń, połączenie i gra lokalna** *(orkiestrator, 2026-12-25)*
  - **Scope:** `client/`, `web/host.js`, `web/index.html`, `build-gry.sh`, `testy/`, wpis w `workspace.blood`.
  - **Requires:** –
  - **Problem:** części nie tworzą jeszcze gry.
  - **Done when:** `./build-gry.sh` składa `dist/`, które działa z serwerem i bez niego, w podkatalogu i po odświeżeniu (zapis lokalny). Eksporty `app_*` są takie jak w `stage/preview/app.blood`. Napisy nad figurkami idą za sceną i nie nachodzą na siebie, na pasek ani na wskazówkę. P15, P16, P20 i P22 spełnione, budżety z `docs/architektura.md` dotrzymane.
  - **Tests:** zgodność skrótu natywnie i w WASM na 50 nagranych rozgrywkach; Chromium bez okna wczytuje grę, wygrywa krótką misję, przeżywa zerwanie połączenia i restart serwera, nie ma błędów w konsoli; zrzuty przy czterech szerokościach. Testy działają w CI.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Scenariusze: kaplica, kruchta, sala stróżów i krótkie misje** *(orkiestrator, 2026-12-25)*
  - **Scope:** `scenarios/`, `scenarios/*_tests.blood`, wpis w `workspace.blood`.
  - **Requires:** –
  - **Problem:** w nowym formacie nie ma żadnej opowieści.
  - **Done when:** `ostatnia-warta.json` ma pierwszą połowę kampanii z `docs/projekt.md`: kaplicę z rozmowami przy świecy, kruchtę jako wdrożenie z rozdz. 7 interfejsu, salę stróżów z Odźwiernym, dylematy 1, 2 i 4, dwa tropy, zegar i pierwszy talent. `krypta-strozow.json` i `relikwia-kaplicy.json` zachowują mapy, imiona i teksty ze starych plików. Proza po polsku: krótka, każda osoba mówi swoim głosem, żadna odpowiedź nie jest oczywiście zła, każda porażka ma ciekawy skutek.
  - **Tests:** `review` bez uwag, 200 gier każdego scenariusza bez zapętleń, cele kalibracji starć, każda scena i odpowiedź osiągalna.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja prozy i logiki `claudeAgent/claude-fable-5-2` (medium).

- **Rdzeń: opis języka scenariuszy wyprowadzony z typów** *(właściciel, 2026-12-25)*
  - **Scope:** `core/described.blood`, komentarze i `@derive` w `core/content.blood`, `core/command.blood`, `core/talents.blood`, `server/guide.blood`, `server/agent.blood` z testami.
  - **Requires:** –
  - **Problem:** język scenariuszy jest opisany trzy razy: w typach, w kontroli i ręcznie w przewodniku agenta, więc opisy mogą się rozjechać. Poligon i edytor potrzebują jednego źródła.
  - **Done when:** `@derive(krypta.core.Described)` daje dla każdego typu nazwę, opis, pola, warianty, wartości domyślne, granice i to, na co wskazuje identyfikator. `mission_guide {topic?}` i schemat `act` powstają z tego opisu.
  - **Tests:** test chodzi po opisie, a nie po ręcznej liście: każde pole ma wyjaśnienie, klucze zgadzają się z JSON-em, a granice z `review`; nowy wariant bez opisu wywraca test.
  - **Model:** `claudeAgent/claude-sonnet-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Przejścia: nagrane gry z oczekiwaniami i zapis pokrycia** *(właściciel, 2026-12-25)*
  - **Scope:** `core/walkthrough.blood` i `core/trace.blood` z testami, `start` w `Setup` (`core/command.blood`, `core/engine.blood`), `tools/scenario.blood`, argument `start` w `server/agent.blood`, `docs/testy.md`, `docs/zasady.md`.
  - **Requires:** Rdzeń: opis języka scenariuszy wyprowadzony z typów
  - **Problem:** nie ma formatu na nagraną grę z oczekiwaniami, późnej sceny nie da się sprawdzić bez grania od początku, a dziennik zdarzeń nie mówi, co silnik naprawdę wykonał.
  - **Done when:** `krypta.core.Walkthrough`, `Setup.start`, `krypta.core.Trace` i `--napraw` działają według rozdziału „Poligon” w `docs/testy.md`. `start_mission` przyjmuje `start`. Stare zapisy bez `start` wczytują się tak jak dotąd.
  - **Tests:** każde pole kroku umie wywrócić przejście i mówi, na którym kroku i dlaczego; zapis pokrycia nie zmienia skrótu żadnej z losowych gier i nie spowalnia zwykłej gry (pomiar w PR-ze); `start` przeżywa zapis, restart serwera i drugą kartę.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Poligon: scena z każdą funkcją silnika** *(właściciel, 2026-12-25)*
  - **Scope:** `poligon/`, `Described` na `Event` w `core/command.blood`, `KRYPTA_SHELF` w `server/main.blood`, `docs/testy.md`, wpis w `workspace.blood`.
  - **Requires:** Przejścia: nagrane gry z oczekiwaniami i zapis pokrycia
  - **Problem:** nie ma jednego miejsca, które używa wszystkiego, co potrafi silnik, i nic nie mówi, czego żaden test nie dotyka.
  - **Done when:** `poligon/poligon.json`, dwa małe pliki obok i nagrane przejścia spełniają rozdział „Poligon” z `docs/testy.md`: dziewięć stanowisk i trzy warunki pokrycia z listą braków po nazwie. W poligon da się zagrać jak w zwykłą misję.
  - **Tests:** usunięcie dowolnej rzeczy z poligonu albo dodanie wariantu do typu wywraca test z nazwą braku; każde przejście pada, gdy zepsuć regułę, którą sprawdza (co najmniej jedno zepsucie na stanowisko).
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Edytor: szkic, adresy i zmiany** *(właściciel, 2026-12-25)*
  - **Scope:** `editor/` (nowy pakiet), `docs/edytor.md`, wpis w `workspace.blood`.
  - **Requires:** Przejścia: nagrane gry z oczekiwaniami i zapis pokrycia
  - **Problem:** scenariusz da się dziś tylko podmienić w całości, więc agent przepisuje 80 kB, żeby przesunąć jedną skrzynię.
  - **Done when:** rozdziały 2, 3 i 7 z `docs/edytor.md` działają w czystym pakiecie: adresy, osiem zmian, historia, odwołania, spis treści, mapa z legendą, drzewo rozmowy, zderzenie wersji.
  - **Tests:** własność na losowych ciągach zmian (cofnięcie wszystkiego daje te same bajty, żaden ciąg nie wywraca programu, wynik zawsze da się wczytać); test chodzi po opisie języka i zmienia każde pole; `rename`, `copy` i `resize` na prawdziwej kampanii nie zostawiają zawisłych odwołań, których odpowiedź nie wymienia.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Edytor: narzędzia agenta** *(właściciel, 2026-12-25)*
  - **Scope:** `server/`, `testy/mcp.mjs`, `.agents/skills/build-game/`, `docs/edytor.md`, `docs/architektura.md`.
  - **Requires:** Edytor: szkic, adresy i zmiany
  - **Problem:** agent nie ma czym budować: brakuje szkiców, podglądu, próbnego przejścia i publikacji.
  - **Done when:** narzędzia z rozdziału 4 `docs/edytor.md` (poza `picture`) działają przez MCP i z terminala (`krypta.server.call.main`), szkice i historia przeżywają restart, `check_mission` i `save_mission` znikają, a `build-game` prowadzi przez nowe narzędzia.
  - **Tests:** reaktor w pamięci i prawdziwe gniazdo: zbudowanie małej gry od pustego szkicu do półki samymi narzędziami, kontrola dokończona w drugim wywołaniu, dwóch autorów naraz, dysk pełny i plik uszkodzony, granice rozmiaru, stół nie czeka na kontrolę.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Scenariusze: skryptorium, ossuarium, mur i zakończenia** *(orkiestrator, 2026-12-25)*
  - **Scope:** `scenarios/ostatnia-warta.json`, `scenarios/*_tests.blood`, `docs/projekt.md`; w `core/` tylko warunek „rzecz świeci” (`lit`), bez którego znicze maga nie mają znaczenia, a jeśli poligon już jest, jego napis i przejście w `poligon/`.
  - **Requires:** Scenariusze: kaplica, kruchta, sala stróżów i krótkie misje; Rdzeń: opis języka scenariuszy wyprowadzony z typów
  - **Problem:** kampania nie ma drugiej połowy ani finału.
  - **Done when:** trzy starcia, dylematy 3 i 5, wszystkie cztery tropy, trzy drogi do muru, pięć zakończeń i epilog z faktów. Punkt bez powrotu jest nazwany. Żadna śmierć ani porażka nie zamyka finału.
  - **Tests:** każde zakończenie osiągnięte w symulacji i osobno nagraną listą komend; finał dostępny z każdym pojedynczym tropem; cele kalibracji z `docs/projekt.md`.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja prozy i logiki `claudeAgent/claude-fable-5-2` (medium).

- **Nocne sprawdzenia i mutacje** *(właściciel, 2026-12-25)*
  - **Scope:** `.github/workflows/nocne.yml`, `testy/mutacje.mjs`, `docs/testy.md`; brakujące testy tylko w nowych plikach (`core/mutants_tests.blood`, `server/mutants_tests.blood`), żeby nie wchodzić w cudze.
  - **Requires:** Scenariusze: kaplica, kruchta, sala stróżów i krótkie misje
  - **Problem:** PR nie ma czasu na sanitizery, setki ziaren i sprawdzenie, czy testy w ogóle coś łapią.
  - **Done when:** raz na dobę działa to, co opisuje rozdział „Nocne sprawdzenia” w `docs/testy.md`. Czerwona noc zakłada jedno zgłoszenie z ziarnem albo miejscem i nie zakłada drugiego, dopóki tamto jest otwarte. Ten sam zestaw da się uruchomić jedną komendą lokalnie. Nowy pakiet wchodzi do mutacji jednym wierszem.
  - **Tests:** celowo zepsuty kod daje czerwony wynik w każdej części; pierwsza pełna noc jest zielona, a przeżyte mutacje w `core` i `server` mają nowe testy albo uzasadnienie w PR-ze.
  - **Model:** `claudeAgent/claude-sonnet-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Programowa karta graficzna: scena bez przeglądarki** *(właściciel, 2026-12-25)*
  - **Scope:** `stage/soft/` (nowy pakiet) z testami i wzorcami, `testy/` (porównanie z WebGL2), wpis w `workspace.blood`.
  - **Requires:** –
  - **Problem:** obraz sceny istnieje tylko w przeglądarce z kartą graficzną, więc agent buduje miejsca na ślepo, a testy nie widzą, co się narysowało.
  - **Done when:** druga warstwa usługi `Gpu` rysuje programowo tę samą scenę tym samym kodem `stage` i oddaje PNG 1024×768 poniżej 2 s w wydaniu. Wynik jest co do bajta taki sam na każdej maszynie.
  - **Tests:** wzorce obrazu małych scen; porównanie z WebGL2 w Chromium w opisanej granicy różnic; każdy program cieniujący i każda funkcja `Gpu` użyte; usługa wywołana źle mówi, co jest nie tak, zamiast wywrócić program.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Obraz miejsca dla agenta** *(właściciel, 2026-12-25)*
  - **Scope:** narzędzie `picture` w `server/`, widok `plan` w `stage/soft/`, `testy/mcp.mjs`, `poligon/tests/`, `.agents/skills/build-game/`, `docs/edytor.md`.
  - **Requires:** Klient WASM: odtwarzanie zdarzeń, połączenie i gra lokalna; Edytor: narzędzia agenta; Programowa karta graficzna: scena bez przeglądarki; Poligon: scena z każdą funkcją silnika
  - **Problem:** programowa scena jest gotowa, ale agent nie ma jej jak obejrzeć.
  - **Done when:** `picture` oddaje PNG i opis pól w widokach `scene` i `plan`, z wycinkiem `around`, w granicach rozdziału 5 `docs/edytor.md`, także ze szkicu z błędami w innych miejscach.
  - **Tests:** wzorce obrazu dla stanowisk poligonu; opis zgadza się z mapą; rozmiar odpowiedzi w granicy; stół nie czeka na rysowanie.
  - **Model:** `claudeAgent/claude-sonnet-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Poligon w przeglądarce** *(właściciel, 2026-12-25)*
  - **Scope:** `testy/`, `.github/workflows/testy.yml`; w `client/`, `hud/`, `stage/` tylko naprawy znalezionych usterek.
  - **Requires:** Klient WASM: odtwarzanie zdarzeń, połączenie i gra lokalna; Poligon: scena z każdą funkcją silnika
  - **Problem:** poligon sprawdza rdzeń, a nie to, co widzi gracz.
  - **Done when:** sterownik odgrywa przejścia poligonu przy otwartej karcie, każde zdarzenie ma obsługę, a karta zgadza się skrótem z serwerem po każdym kroku. Zrzut każdego stanowiska jest artefaktem CI.
  - **Tests:** zdarzenie bez obsługi, błąd w konsoli albo rozjazd skrótu wywraca przebieg z nazwą przejścia i kroku.
  - **Model:** `claudeAgent/claude-sonnet-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Własne istoty w danych** *(właściciel, 2026-12-25)*
  - **Scope:** `core/`, `stage/actors.blood`, `client/`, `hud/`, `poligon/`, `docs/zasady.md`.
  - **Requires:** Klient WASM: odtwarzanie zdarzeń, połączenie i gra lokalna; Scenariusze: skryptorium, ossuarium, mur i zakończenia; Poligon: scena z każdą funkcją silnika
  - **Problem:** istoty są wpisane w kod, więc z edytora wyjdzie zawsze gra o szkieletach.
  - **Done when:** scenariusz może mieć własne rodzaje istot: nazwa, wygląd z istniejących modeli i barwa, PW, obrona, szybkość, cechy, ataki, wrażliwość, zachowanie bota i koszt w budżecie. Wbudowane rodzaje opisuje ten sam format. Kampania nie zmienia skrótów.
  - **Tests:** poligon ma własną istotę każdego zachowania; granice w `review`; losowe istoty w losowych grach nie wywracają silnika ani bota; edytor zmienia je bez zmian w `editor/`, bo zna je z opisu języka.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Nastrój miejsca w danych** *(właściciel, 2026-12-25)*
  - **Scope:** `core/content.blood`, `core/review.blood`, `stage/`, `client/`, `sound/`, `poligon/`, `docs/zasady.md`.
  - **Requires:** Własne istoty w danych
  - **Problem:** każde miejsce wygląda i brzmi jak ta sama krypta.
  - **Done when:** miejsce może mieć nastrój: barwę i siłę światła, odcień kamienia i podłogi, tło dźwiękowe z listy. Wartości domyślne dają dokładnie dzisiejszy obraz i dźwięk. Czytelność z `docs/interfejs.md` zostaje w każdym dozwolonym nastroju.
  - **Tests:** dwa nastroje w poligonie ze wzorcami obrazu; skrajne wartości nadal odróżniają podłogę, ścianę i zasięg; dźwięk każdego tła spełnia granice z testów `sound`.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Gra od początku do końca: jakość i dostępność** *(orkiestrator, 2026-12-25)*
  - **Scope:** `hud/`, `desk/`, `client/`, `web/`, `testy/`.
  - **Requires:** Klient WASM: odtwarzanie zdarzeń, połączenie i gra lokalna; Scenariusze: skryptorium, ossuarium, mur i zakończenia
  - **Problem:** nikt jeszcze nie przeszedł całej kampanii w przeglądarce.
  - **Done when:** kampania przejdzie w Chromium do dwóch różnych zakończeń, także przy 390 px, samą klawiaturą i z agentem jako Ilsa. `docs/interfejs.md` 9 i 10 spełnione. Znalezione usterki naprawione z testem, a punkty `docs/parytet.md` sprawdzone jeden po drugim.
  - **Tests:** nagrane przejście w CI, drzewo dostępności bez elementów bez nazwy, zrzuty każdego ekranu przy czterech szerokościach i przy 150% tekstu.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Przełączenie: Blood zamiast Rust** *(orkiestrator, 2026-12-25)*
  - **Scope:** całe repozytorium; nic innego nie idzie równolegle.
  - **Requires:** wszystkie pozycje powyżej
  - **Problem:** obok nowej gry leży stara i to ją publikuje `pages.yml`.
  - **Done when:** znikają `crates/`, `Cargo.*`, `rustfmt.toml`, `missions/`, `tools/*.mjs`, `tools/package*.json`, stare GLB, `build-web.sh` i `.github/workflows/rust.yml`; `build-gry.sh` staje się `build-web.sh`; `pages.yml` buduje grę w Blood, uruchamia testy i publikuje ją przy każdym pushu do `main`; `shell.nix` nie ma Rust ani Node, jeśli testy ich nie potrzebują; `README.md`, `AGENTS.md`, `docs/architektura.md` i zrzut `docs/walka.png` opisują stan po zmianie, a `docs/parytet.md` znika, gdy wszystkie punkty są sprawdzone.
  - **Tests:** pełna bramka i budowanie w czystej powłoce Nix; `rg -i 'bevy|cargo|rust'` zwraca tylko historię decyzji; po publikacji strona wczytuje grę i pozwala zacząć kampanię.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Edytor w przeglądarce: połączenie, lista i formularze** *(właściciel, 2026-12-25)*
  - **Scope:** `core/protocol.blood`, `server/`, `desk/`, `hud/`, `client/`, `web/`, `testy/`, `docs/interfejs.md`, `docs/architektura.md`.
  - **Requires:** Edytor: narzędzia agenta; Przełączenie: Blood zamiast Rust
  - **Problem:** szkice są dostępne tylko dla agenta; przeglądarka nie zna ich protokołu ani ekranów.
  - **Done when:** karta dostaje szkice, historię i postęp kontroli tym samym kanałem co stół, a zmiany wysyła jako te same `Edit`. Działa lista szkiców i formularz każdego typu z opisu języka, z błędami przy polach, według rozdziału 6 `docs/edytor.md`.
  - **Tests:** każda czynność z ekranu daje tę samą zmianę co narzędzie agenta; formularz powstaje dla każdego typu z opisu; zderzenie wersji i zerwanie połączenia nie gubią wpisanego tekstu; zrzuty przy czterech szerokościach.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Edytor w przeglądarce: miejsce** *(właściciel, 2026-12-25)*
  - **Scope:** `desk/`, `hud/`, `client/`, `web/`, `testy/`, `docs/interfejs.md`.
  - **Requires:** Edytor w przeglądarce: połączenie, lista i formularze
  - **Problem:** człowiek nie widzi, co buduje agent, i nie może sam niczego przesunąć na mapie.
  - **Done when:** miejsce w 3D z siatką, osiem narzędzi mapy, zaznaczanie, przeciąganie i praca agenta na żywo działają według rozdziału 6 `docs/edytor.md`, także samą klawiaturą i przy 390 px.
  - **Tests:** miejsce zbudowane myszą, klawiaturą i narzędziami agenta daje ten sam JSON; cofanie przy dwóch autorach; zrzuty przy czterech szerokościach.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Edytor w przeglądarce: opowieść i sprawdzenie** *(właściciel, 2026-12-25)*
  - **Scope:** `desk/`, `hud/`, `client/`, `web/`, `testy/`, `docs/interfejs.md`.
  - **Requires:** Edytor w przeglądarce: miejsce
  - **Problem:** scen, rozmów, celów i zakończeń nie da się obejrzeć ani zmienić na ekranie.
  - **Done when:** drzewo sceny, drużyna, świat, `Sprawdź` z postępem, `Zagraj` z powrotem do szkicu i `Na półkę` działają według rozdziału 6 `docs/edytor.md`.
  - **Tests:** szkic małej gry zbudowany od zera klikaniem w Chromium trafia na półkę i da się go przejść; drzewo dostępności bez elementów bez nazwy; zrzuty przy czterech szerokościach i przy 150% tekstu.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Próba generalna: agent buduje grę od zera** *(właściciel, 2026-12-25)*
  - **Scope:** `scenarios/`, `testy/`, `.agents/skills/build-game/`, `docs/edytor.md`; w `editor/` i `server/` tylko naprawy znalezionych usterek.
  - **Requires:** Edytor: narzędzia agenta; Obraz miejsca dla agenta; Własne istoty w danych; Nastrój miejsca w danych; Edytor w przeglądarce: opowieść i sprawdzenie
  - **Problem:** nikt nie sprawdził, że jedno zdanie wystarczy, żeby powstała gra.
  - **Done when:** trzech agentów z różnych rodzin modeli, znających tylko narzędzia i umiejętność `build-game`, buduje z jednego zdania trzy różne gry spełniające rozdział 8 `docs/edytor.md`. Miejsca, w których utknęli, są poprawione w narzędziach albo w umiejętności, a najlepsza gra zostaje w menu.
  - **Tests:** zapis wywołań jednego z agentów odtwarza się w CI i kończy tą samą grą na półce.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `claudeAgent/claude-fable-5-2` (medium).
