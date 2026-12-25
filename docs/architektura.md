# Architektura

## Zasada

Rdzeń zna zasady i nic poza nimi. Reszta pyta go o widok i wysyła komendy. Klient i serwer uruchamiają ten sam rdzeń, więc przez sieć idą tylko komendy i skróty stanu.

```
scenariusz (JSON) + Setup + komendy
        │
      core ── View, Legal ──► desk ──► komendy
        │                      │
        └── zdarzenia ──► client ──► stage (obraz), hud (HTML), sound
                               │
                      server ◄─┴─► agent AI (MCP)
```

## Pakiety

Każdy katalog to osobny pakiet Blood z własnym `package.blood` i osobny zakres pracy.

| Katalog | Przestrzeń nazw | Rola | Zależy od | `caps` |
|---|---|---|---|---|
| `core/` | `krypta.core` | zasady, stan, opowieść, boty, kontrola scenariuszy, opis dla agentów | – | brak |
| `models/` | `krypta.models` | binarny format figurek i planszy (`bind.Pack`) | – | brak |
| `stage/` | `krypta.stage` | scena 3D: plansza, światło, figurki, efekty, kamera; nie zna zasad | `models` | brak |
| `stage/soft/` | `krypta.stage.soft` | usługa `Gpu` w samym programie: ta sama scena jako PNG, bez przeglądarki *(w budowie)* | `stage`, `image` | brak |
| `stage/web/` | `krypta.stage.web` | usługa `Gpu` na WebGL2 z `web/host.js` | `stage` | `ffi` |
| `stage/preview/` | `krypta.stage.preview` | strona próbna sceny i wzór eksportów `app_*`, których oczekuje `host.js` | `stage`, `stage/web` | `ffi` |
| `desk/` | `krypta.desk` | co gracz wybrał i co z tego wynika; wejście → komenda, wskazówki, ustawienia | `core` | brak |
| `hud/` | `krypta.hud` | `View` + stan `desk` → HTML; bez skutków ubocznych | `core`, `desk` | brak |
| `hud/preview/` | `krypta.hud.preview` | zapisuje wszystkie ekrany jako strony do obejrzenia | `hud` | pliki |
| `sound/` | `krypta.sound` | synteza efektów i tła w 48 kHz (bez plików i bez zdarzeń gry); klient liczy je w Web Workerze z drugą instancją modułu | `audio` | `Fs` (wymóg `audio`) |
| `sound/preview/` | `krypta.sound.preview` | zapisuje wszystkie efekty i pętle jako WAV i stronę do odsłuchu | `sound`, `audio` | pliki |
| `client/` | `krypta.client` | klient bez przeglądarki: rozgrywka, odtwarzanie zdarzeń, połączenie, gra lokalna, napisy, dźwięki; to, co ma zrobić strona, oddaje listą `Act` | `core`, `desk`, `hud`, `stage`, `sound` | `Fs` (wymóg `audio`) |
| `client/web/` | `krypta.client.web` | moduł WASM: eksporty `app_*` i usługa strony `page_*` | `client`, `stage/web` | `ffi` |
| `client/shelf/` | `krypta.client.shelf` | sprawdza scenariusze i układa je ze spisem obok strony, dla gry bez serwera | `core` | pliki |
| `testy/record/` | `krypta.testy.record` | nagrywa gry natywnie do porównania z WASM | `core` | pliki |
| `editor/` | `krypta.editor` | szkic, adresy, zmiany i historia ([edytor.md](edytor.md)); bez plików, sieci i zegara *(w budowie)* | `core` | brak |
| `server/` | `krypta.server` | wspólny stół na `127.0.0.1`: strona, wypychanie zmian, MCP | `core`, `http`, `mcp` | sieć, pliki, zegar |
| `tools/` | `krypta.tools` | przygotowanie modeli z KayKit, kontrola i wyważanie scenariuszy z wiersza poleceń | `core`, `models`, `image` | pliki |
| `web/` | – | `index.html`, `style.css`, `host.js` | – | – |
| `scenarios/` | `krypta.scenarios` | scenariusze JSON w nowym formacie i testy, które je rozgrywają | `core` | brak |
| `poligon/` | `krypta.poligon` | scenariusz z każdą funkcją silnika i nagrane przejścia ([testy.md](testy.md)) | `core` | pliki (w testach) |

**JavaScript** istnieje tylko w `web/host.js` i robi to, czego WASM nie umie: wczytuje moduł z postępem, wykonuje wywołania WebGL2, łata DOM gotowym HTML-em z `hud`, przekazuje wejście, gra próbki, zapisuje w `localStorage`, otwiera połączenie. Bez zasad gry, tekstów dla gracza i bibliotek. Cel: poniżej 500 wierszy.

## Rdzeń: moduły

Typy są gotowe i stanowią kontrakt: `content`, `command`, `state`, `view`, `talents`, `catalog`, `check`, `grid`, `rng`, `engine`. Zmiana typu to zmiana kontraktu: opisz ją w PR-ze.

| Plik | Odpowiada za | Główne funkcje |
|---|---|---|
| `engine` | rozgrywka, kolejność w komendzie, kolejka momentów | `Game.new(move scenario, setup)`, `Game.apply(mut g, command) -> Vec<Record>`, `begin` i `perform` dla symulacji, `trigger(w, mut p, moment)`, `Game.checksum` |
| `sight` | wzrok, światło, mgła, zauważanie, alarm; co zasłania poza murem, mówi `State.barriers(s)` | `sees(w, s, a, b)`, `known(w, s, side)`, `look(w, mut p)`, `rouse(w, mut p, foe)` |
| `path` | zasięg, drogi i jedyny sposób chodzenia | `reach(w, s, unit, budget) -> Reach`, `Reach.stops`, `walk` |
| `attempt` | próby poza walką: rachunek, pomoc towarzysza, rzut, iskra za porażkę | `attempt_odds`, `attempt` |
| `battle` | inicjatywa, tury, ciosy, czar, pomoc, odpychanie, zapowiedzi, powalenie, odwrót, zgubiony trop | `attack_odds`, `strike`, `cast`, `hurt`, `shove`, `next_turn`, `withdraw` |
| `field` | marsz, chwila, hałas, nasłuchujący | `march`, `moment_passes`, `noise`, `Game.hearers(g, at, loud)`, `Game.step_noise(g, unit, at, together)`, `Game.throws(g, unit)` |
| `talents` | dwanaście talentów: czynności z celem i reguły, które pozostałe moduły wołają w swoich miejscach | `trick`, `tricks`, `Game.snares(g, unit)`, `intent` |
| `things` | czasowniki rzeczy, ogień, schody i podróż | `verbs`, `use_thing`, `ignite`, `burn`, `set_lit`, `set_open`, `reveal`, `travel` |
| `story` | warunki, skutki, sceny, rozmowy, cele, zegary, zakończenia | `holds`, `affect`, `happen(w, mut p, moment)`, `choose` |
| `camp` | postój, nocleg, talenty, klęska | `rest`, `learn`, `defeat` |
| `director` | skutki mistrza gry i ich granice | `direct` |
| `bot` | wrogowie i drużyna w symulacji | `foe_action(w, s, unit)`, `Mind.new(w, seed)`, `party_command(w, s, mut mind)` |
| `legal`, `sheet` | czynności z rachunkiem, widok | `Game.legal(g, unit)`, `Game.path(g, unit, to)`, `Game.blast(g, unit, at)`, `Game.view(g, perspective)`, `Game.looks(g, at, perspective)`: jak wygląda pole |
| `text` | opis dla agentów i dziennik | `Game.describe(g, perspective)`, `summarize(records)` |
| `review` | granice i nazwy w scenariuszu | `review(scenario) -> Vec<str>`, `playable(scenario)`, `only_notes(notes)`, `Setup.vet(scenario)`: odmowa złego `start` |
| `outlook` | co jest osiągalne, zapętlenia, koniec opowieści; woła je `review` | `survey` |
| `described` | opis języka scenariuszy wyprowadzony z typów | `@derive(Described)`, `Book.game()`, `Book.find`, `Book.reachable`, `Book.unfold(root, json)`: wszystkie wartości w dokumencie z ich typami |
| `walkthrough` | nagrane gry z oczekiwaniami ([testy.md](testy.md), „Poligon”) | `review_walks(scenario, walks)`, `Walkthrough.play(world) -> Playback`, `Walkthrough.reseed(world)`, `Stumble.text(walkthrough)` |
| `trace` | zapis tego, co silnik wykonał, i braki w pokryciu; w zwykłej grze wyłączony (`Play.traced`) | `Trace`, `Book.gaps(files, runs) -> Gaps`, `Gaps.text`, `@derive(Tagged)`: nazwa wariantu jak w JSON-ie |
| `sim` | gry botów i raport | `Report.play(mut r, world, setup)` po jednej grze albo `Rehearsal.new` i `advance(world, most)` po kilka komend, a na końcu `Report.add`; `Report.text`, `Report.winnable`, `replay(world, setup)` |

Rdzeń ufa temu, co przeszło kontrolę, i jej nie powtarza, dlatego moduł w przeglądarce jej nie zawiera. Kto dostaje scenariusz z zewnątrz, woła `review`, zanim zbuduje świat, a kto dostaje `Setup`, `Setup.vet`, zanim zacznie grę. Robią to stół serwera (także po restarcie) i wykonanie przejścia.

Funkcje rdzenia dostają świat do odczytu i komendę w toku do zmiany: `fn strike(w: World, mut p: Play, …)`. `Game.apply` pracuje na kopii stanu i podmienia ją po sukcesie.

Cztery pułapki, o których silnik nie przypomni:

- Każde `hurt` i `trigger` może uruchomić scenę, a ta przenieść drużynę, także na inne wejście tego samego miejsca. Zapamiętaj miejsce i długość dziennika, a zaraz potem zapytaj `p.left(place)` i `p.travelled(since)`: po podróży reszta czynności przepada, a w nowym miejscu numery istot i rzeczy znaczą co innego.
- Scen szuka się przez `trigger`, nigdy wprost przez `happen`: w trakcie rozmowy moment ma poczekać w `State.due`.
- Krok ma opis `Bran idzie na [4, 7].`, więc dziennik składa się z `summarize`, a nie wprost z `Record.line`: z ciągu kroków jednej istoty zostaje ostatni.
- Istoty nie usuwa się z listy w trakcie walki, bo kolejka trzyma numery. Służy do tego `present: false`. Podróż zeruje `battle`.

## Opis języka scenariuszy

Jedynym źródłem są typy (`content`, `command`, `talents`). Każdy, który da się napisać w scenariuszu, komendzie, `Setup` albo przejściu, ma `@derive(Described)`, a `Book.game()` zbiera z nich księgę: typ, wariant i pole z opisem z komentarza `///`, klucz JSON, rodzaj (tekst, liczba, tak/nie, pole mapy albo inny typ), czy to lista, czy jest wymagane, wartość domyślną i to, co mówią atrybuty `@Described`:

| Atrybut | Co znaczy |
|---|---|
| `rename` | klucz JSON inny niż nazwa pola; powtarza `@std.Json(rename:)`, bo tamtych atrybutów wyprowadzenie nie widzi |
| `refers` | na którą listę wskazuje identyfikator (`krypta.core.Refers`); literówkę odrzuca kompilator. Ma go każde pole z identyfikatorem, także w komendach. `Refers.lists` mówi, w których listach ta nazwa jest zdefiniowana (po tym `rename` znajduje odwołania), a `Refers.builtins` dodaje nazwy, które gra zna sama |
| `open` | obok listy z `refers` wolno wpisać nową nazwę (mówca, nazwa faktu w `set` i `add`) |
| `kinds` | rodzaje rzeczy, przy których pole działa (`to` przy schodach) albo na które może wskazywać (`light` na znicz); `review` daje uwagę o martwym polu |
| `min`, `max` | granice liczby, te same co w `review`, a w komendach te same co w silniku |
| `least`, `most` | najmniej i najwięcej znaków tekstu albo elementów listy, jak wyżej |
| `default` | domyślna wartość wyliczenia jako napis; bez niej takie pole nie skompiluje się |

Komentarze nad typami czyta autor scenariusza, więc mówią o grze, a nie o kodzie. `core/described_tests.blood` chodzi po księdze, więc nowy typ, wariant i pole obejmuje sam: każdy ma opis, lista pól i wariantów zgadza się ze źródłem i z JSON-em, `refers`, granice i `kinds` pilnuje `review`, a pole bez atrybutu dostaje skrajną wartość i `review` nie może jej odrzucić. `core/refers_tests.blood` sprawdza to samo dla komend przez silnik i zbiera z księgi wszystkie odwołania. Z księgi powstają `mission_guide`, pole `action` w `act` i listy wartości w schematach narzędzi. Liczby w przewodniku to `catalog` i stałe rdzenia.

Nowy wariant bez komentarza wywraca test. Do przewodnika i schematów trafia bez niczyjej pomocy.

## Scena, stół i pasek

- `stage` nie zna `core`. Dostaje pola, wysokości, jasność 0-255, figurki (`id`, model, animacja, położenie, obrót, barwa podstawki, pochodnia) i obszary do podświetlenia. Oddaje pole pod kursorem i położenie punktu na ekranie; punktu za kamerą nie ma. Grafikę woła przez usługę `Gpu`; testy podstawiają warstwę, która zapisuje wywołania. `open` czyści figurki, obszary i mgłę, więc po nim trzeba podać wszystko od nowa.
- `desk` jest maszyną stanów bez grafiki, sieci i zegara. Całe wejście to `Desk.handle(scene, event) -> Vec<Order>` (`desk/event.blood`), więc test to ciąg zdarzeń, oczekiwane polecenia i to, co widać w `hud.regions`. Typy stanu (`desk/state.blood`) nie pozwalają zapisać karty bez rzutu ani arkusza stołu poza grą.
  - Klient podaje scenę z `d.scene(game)`, zawsze tę, którą gracz widzi, także na ekranie początkowym, gdy ma już grę. Liczy ją po zmianie stanu, a po zmianie prowadzącego woła tylko `Desk.regrip` (pola rzutu i linki). Dokąd prowadzi droga, mówi `Desk.heading`; ją, obszar czaru i krąg hałasu bierze z `Game`, a palne rzeczy z `krypta.desk.kindling`.
- `hud.regions(Frame)` zwraca HTML 15 stałych obszarów zawsze w tej samej kolejności, a `hud.marks(Frame)` znaczniki elementu `<html>`, po których styl rozpoznaje ekran, tryb i ustawienia. Elementy mają stałe `id`, a przyciski `data-do` z gotową `krypta.desk.Decision`. Obszar `turn` jest tylko dla czytnika: ogłasza zmianę tury.
- `hud.regions` nie zna położenia napisów nad figurkami. `hud.tags(Frame)` mówi, nad czym stoi każdy z nich i który ustępuje, gdy brakuje miejsca, a `hud.floats` daje HTML liczb obrażeń. Miejsca liczy klient (`client/stickers.blood`), strona tylko mierzy elementy i je przesuwa.

## Klient

**Trzy stany** (`client/story.blood`). `truth` to stan po wszystkich przyjętych komendach, `game` to ten, który gracz widzi i z którego stół liczy, co wolno, a `mid` to `game` z naniesionymi zdarzeniami, które właśnie się odtwarzają. Z `mid` są figurki, PW, obecność, tura i runda, światło, mgła i rzeczy; cele, zegary, zapasy, rozmowa i czynności zostają sprzed komendy. Gdy tura na ekranie należy już do kogoś innego, pasek nie ma czynności.

**Komenda** idzie zawsze tą samą drogą, własna, agenta i mistrza gry: `Story.apply` na `truth`, porównanie skrótu, zdarzenia na kolejkę (`client/replay.blood`). Po ostatnim wszystkie trzy stany się schodzą, a stół dostaje `Table`. Zdarzenia z `seen: false` odpadają od razu.

**Odtwarzanie.**

- Jedno po drugim, a nadwyżka czasu przechodzi na następne. Kroki różnych istot, które następują po sobie, dzieją się naraz; tak samo pojawienia się i zniknięcia.
- Każdy rodzaj zdarzenia ma wiersz w `client/events.blood`; nowy nie skompiluje się bez obsługi.
- Gdy za odtwarzaną komendą czeka już następna, a do pokazania zostało ponad 80 zdarzeń, gra przeskakuje do końca bez dymków, dźwięków i ciał. Jedna długa komenda nie jest zaległością.
- Kwestia czeka na przeczytanie tylko wtedy, gdy po niej w tej samej komendzie coś się jeszcze dzieje na planszy. Dymek z końca komendy nie wstrzymuje gracza. Kwestie trwającej rozmowy stoją na jej ekranie, a po ostatniej odpowiedzi w dymku.
- Kość własnej próby toczy się na karcie 0,7 s, zanim widać skutek; cudza nie czeka.

**Kamera** idzie za tym, kto działa, a po wczytaniu całego stołu staje na drużynie w każdym trybie. Przesunięcie przez gracza wyłącza to do następnej tury albo zmiany prowadzącego lub miejsca. Zasłony odsuwają środek obrazu, ale karta spod myszy nie: cel uciekłby spod kursora.

**Połączenie** (`client/wire.blood`). Kanał nieotwarty przy starcie (odmowa albo 8 s ciszy) to gra lokalna do końca wizyty; później to zerwanie i próba co 1,5 s. Powitanie, które nie skończy się w 15 s, i prośba bez odpowiedzi przez 15 s to też zerwanie; spóźniona wiadomość o prośbie, na którą nikt nie czeka, nic nie znaczy. Zły skrót, przeskok wersji i nieczytelna wiadomość łączą od nowa. Po powrocie z tą samą wersją i skrótem odtwarzanie idzie dalej, a stół dostaje `Table { full: true }` i `Restored`, gdy się skończy.

**Bez serwera** pod adresem `events` leży zwykły plik, więc strona poznaje to bez błędu w konsoli. Zapis (`krypta.core.Session`) idzie do `localStorage` po każdej komendzie. Na czas jego wczytywania staje tam znacznik próby: gdyby zapis przerwał program, następnym razem jest odkładany, tak samo jak zapis nieczytelny albo z innym skrótem.

**Strona.** Moduł zmienia ją raz na klatkę: najpierw znaczniki, potem obszary o nowej treści, na końcu fokus. `data-busy` znaczy prośbę w drodze, a `data-moving`, że coś się jeszcze odtwarza albo jedzie kamera; po nich testy poznają spokój. Gdy moduł w swojej klatce przenosi fokus, strona nie woła go z powrotem (`memory.running`). Kliknięcie liczy się, gdy wskaźnik zaczął się i skończył na tym samym przycisku. Eksporty `app_*` są takie jak w `stage/preview/app.blood`; doszły `app_tell` (wszystko, co strona mówi tekstem) i `app_render` (dźwięk w Web Workerze).

**Błędy, które nie zatrzymują gry.** Dźwięk, którego nie da się uruchomić, to cisza i jedno ostrzeżenie w konsoli. O model, którego nie da się pobrać, gra pyta 5 razy, po 2, 4, 8 i 16 s, i idzie bez tej figurki. Po błędzie, który ją zatrzymuje, strona zamyka kanał, worker i dźwięk, a komunikat mówi, czy zawiodło wczytywanie, czy gra.

**Budowanie.** `./build-gry.sh [SCENARIUSZE] [KATALOG]` składa `dist/` w powłoce Nix. Bez potrzebnych narzędzi mówi, czego brakuje, a poprzednie `dist/` podmienia dopiero po udanym budowaniu. Moduł, skrypt i styl mają w nazwie skrót treści. Scenariusz z błędem zatrzymuje budowanie, bo karta bez serwera sama ich nie sprawdza.

## Stół i klient

**Wejście.**

- `Hover` tylko z prawdziwego ruchu myszy, a dotyk to samo `Press`. `web/host.js` słucha wyłącznie zdarzeń `pointer*`, którym przeglądarka nie dorabia do dotyku myszy, i klient sam też jej nie dorabia.
- `Key` niesie miejsce fokusu i `repeat`. Powtórki przytrzymanego klawisza liczą się tylko dla strzałek, a kliknięcia, które przeglądarka robi z przytrzymanego Entera na przycisku, klient nie przekazuje.
- Enter na przycisku z fokusem to `Button` bez wskaźnika. Niedostępny przycisk (`data-why`) daje `Why`.
- `Button` niesie `id`, decyzję z `data-do` i wskaźnik. Przycisk, który nie ma już sensu (z poprzedniego ekranu, spod arkusza, „Rzuć” od innej próby), nie daje żadnego polecenia.

**Serwer.**

- `Send` i `Start` niosą rosnący `id`, który klient oddaje w `Reply`. Odpowiedź z innym numerem niż bieżąca prośba nic nie robi. `Resume` nie ma odpowiedzi.
- `Table { version, full }` idzie po odtworzeniu zdarzeń tej wersji, `Rolled` z czynnością komendy przed nią, `Reply` kiedykolwiek. Przy rozkazie kość towarzysza idzie z czynnością rozkazu. Po `Start` i `Resume` klient podaje `Table { full: true }`; ziarno do `Start` losuje on.
- `Lost` porzuca od razu nową grę i wczytanie: po powrocie nic nie rusza samo. Komenda czeka dalej na pełny stan.
- `Restored` znaczy, że karta wie już wszystko, co serwer: jeśli gra trwa, `Table { full: true }` przyszło **wcześniej**. Dlatego zamyka wszystko, co jeszcze wisi, a przy stole bez widoku (`scene.view` puste) wraca na początek bez `Kontynuuj`.

**Polecenia.**

- `Camera { at }` przenosi kamerę (zmiana tury i miejsca, rozmówca, prowadzący). `Reveal { at }` tylko pilnuje, żeby pole było widać: kamera rusza, gdy stoi ono poza ekranem albo pod kartą czy paskiem.
- `Focus { id, other }`: fokus na `id`, a gdy takiego elementu nie ma, na `other`, który na tym ekranie jest zawsze.
- `Save` to `Prefs` do `localStorage`, z którego powstaje `Desk.new(prefs, saved)`; `saved` mówi, czy jest zapis do wczytania. `Click` to dźwięk przycisku, `Dismiss` zamyka dymek.

## Serwer i agent

Typy wiadomości: `core/protocol.blood`. Wzorce do przeniesienia, sprawdzone na 0.0.22: `~/.cache/krypta-blood-wzorce/{srv,mcpsrv,e2e}`.

**Przeglądarka.** Zmiany płyną przez SSE (`GET /events`, `ToBrowser`), a prośby przez `POST /ask` (`Ask` → `Reply`). Po każdym połączeniu serwer wysyła pełne `table`, gdy gra trwa, a na końcu `library`, dalej tylko `played`. Pierwsze `library` kończy więc powitanie: karta wie wtedy, czy serwer ma grę. Klient, któremu nie zgadza się skrót albo numer wersji, łączy się od nowa i dostaje całość. Wszystko dzieje się w jednym reaktorze `pkg/http`: `SseHub.Memory` rozsyła, pilnuje kolejek i odcina kartę, która nie czyta.

- WebSocket odpada: w `pkg/http` trzeba by samemu napisać zbiór klientów, ping i kontrolę przepływu.
- Przeglądarka trzyma najwyżej 6 połączeń do jednego adresu, dlatego ukryta karta zamyka `/events`, a po powrocie łączy się od nowa.

**Agent.** `POST /mcp`, Streamable HTTP bez sesji. `pkg/mcp` powstał po wersji 0.0.22, więc jest przypięty do commita `6458f632c8ed307cf847e7b504cfc53e0417abd7`; warstwa HTTP jest nasza. Powitanie MCP serwer odtwarza sam, chyba że treść niesie wersję w `_meta`. `wait_for_change` parkuje żądanie przez `Outcome.Pull` i nie zajmuje wątku. Kontrola scenariusza idzie na tym samym mechanizmie po kroku: po jednej mapie, potem po 10 komend próbnej gry (jedna gra dużego scenariusza potrafi trwać sekundy), z `ServerHandle.wake` między krokami, więc inne żądania nie czekają na całość. Po 45 s odpowiada tym, co ma, z wierszem `rozegrane: 57 z 200, dalej trwałoby to za długo`, bo typowy klient MCP zrywa żądanie po minucie. Narzędzie w terminalu limitu nie ma. Kontrole stoją w kolejce i w jednym obrocie posuwa się tylko pierwsza. `start_mission`, start z karty i powrót po restarcie budują świat od razu.

**Program.** `blood run krypta.server.main` słucha na `127.0.0.1:8787`; `KRYPTA_PORT` zmienia port, a `KRYPTA_ROOT` katalog, z którego serwer bierze `dist/` (strona pod `/`), `scenarios/*.json` (tylko przez protokół) i w którym trzyma `saves/`. `KRYPTA_SHELF` zastępuje `scenarios/` innym katalogiem, bezwzględnym albo liczonym od `KRYPTA_ROOT`, np. `poligon`: stamtąd jest menu i tam trafia `save_mission`. Katalog, którego nie ma, kończy start jednym zdaniem i kodem 1. Zapisany stół niesie cały scenariusz, więc wraca także przy innej półce. W żadnym z tych trzech katalogów dowiązanie nie wyprowadzi poza katalog; plików ukrytych z `dist/` nie ma (404). Teksty idą z `charset=utf-8`, a strony HTML nie dają się osadzić w ramce; 206 i 304 mają te same nagłówki o kodowaniu i ramce co 200.

**Kto może pytać.** `Host` to `127.0.0.1` albo `localhost` z portem serwera. `Origin`, jeśli jest, to dokładnie `http://` i ten `Host`. Przeglądarka nie wysyła `Origin`, gdy czyta własną stronę, więc `GET` i `HEAD` przechodzą bez niego; `/events` dodatkowo wymaga, żeby `Sec-Fetch-Site`, jeśli jest, miał wartość `same-origin` albo `none`. `POST /ask` bez `Origin` dostaje 403, `POST /mcp` przechodzi. Podwojony albo nieczytelny `Host`, `Origin` lub `Sec-Fetch-Site` to 403, a nie brak nagłówka. Na `/mcp` każda metoda poza `POST` dostaje 405.

**Granice.** 403 dla obcego `Host` albo `Origin`, 415 dla `POST` bez `application/json`, 413 powyżej 256 KB, 408, gdy żądanie nie dochodzi w całości (5 s ciszy w środku albo 15 s razem), 429 przy 33. karcie i 33. czekającym wywołaniu agenta. Karta, która zalega z odbiorem ponad powitanie i 1 MiB, jest odcinana. Po 20 000 komend `Ask` z komendą i `act` dostają odmowę `Ta rozgrywka jest za długa. Zacznijcie nową.`; nową grę da się zacząć.

**Stół.** Jeden na program. `version` na starcie to 1 i rośnie o 1 z każdą zmianą; po restarcie z zapisu to 2 plus liczba komend. Karta dostaje `table`, gdy gra trwa, i zawsze `library`; `id` zdarzenia SSE to wersja. `save_mission` wysyła wszystkim nowe `library`.

**Narzędzia.** `get_state {perspective?}`, `act {action, perspective?}`, `direct {effects}`, `control {who, by}`, `wait_for_change {since?, timeout_seconds?, perspective?}`, `list_missions`, `mission_guide {topic?}`, `check_mission {mission}`, `save_mission {mission, overwrite?}`, `start_mission {id, seed?, challenge?, start?}`. Odpowiedź po czynności to jej wiersze dziennika, `Wersja N, widok: party.` (albo `director`) i `Game.describe`. `perspective` to domyślnie `party`; `act` bez niej patrzy jak `director`, gdy trwa tura wroga, którym gra agent, a `direct` zawsze. `since` bez wartości to wersja bieżąca, a numer większy od niej (sprzed restartu) kończy czekanie od razu. `timeout_seconds` mieści się w 1-50, domyślnie 30. `check_mission` i `save_mission` błędy z samej kontroli oddają od razu, a gdy ich nie ma, rozgrywają `GAMES` gier i dołączają uwagi do raportu. `mission_guide` bez `topic` daje format scenariusza, przykład i listę tematów (do 16 000 znaków), a z nim `scenario`, `catalog`, `rules` albo `example` (katalog i zasady do 8 000). `save_mission` bez `overwrite` odmawia zajętego id przed próbnymi grami, a po nich, gdy żadna gra nie skończyła się inaczej niż klęską albo utknięciem. `start` w `start_mission` to `Setup.start`: skutki, od których zaczyna się gra ([zasady.md](zasady.md), rozdz. 9).

**Opis dla agenta** (`Game.describe`) ma stałą kolejność: miejsce i tura, mapa z legendą, istoty, rzeczy, cele i zapasy, sprawy mistrza gry, rozmowa, czynności. Czynność to jeden wiersz zakończony JSON-em do pola `action`, który zadziała od razu: gdy najpierw trzeba dojść, jest to ruch. Wyjątkiem jest odmowa, która zdradza coś nowego, np. schody w kaplicy, które płoną poza wzrokiem drużyny: opis nie może o tym uprzedzić. Poza walką tę samą czynność różnych bohaterów reprezentuje ten, komu pójdzie najlepiej, a gdy któregoś prowadzi agent, widać tylko jego bohaterów. Linki widzi drużyna i mistrz gry. Gdy wrogami gra agent, widok mistrza gry nie mówi o nich nic i nie podaje czynności bohaterów, którymi agent nie gra. Typowa walka to 2500-4000 znaków. Całość ma najwyżej 20 000 bajtów. Każda część ma własny limit i mówi, ile wierszy pominęła, a czynności dostają miejsce pierwsze, bo bez nich nie da się grać.

**Zapis.** Serwer po każdej komendzie zapisuje `Session` do `saves/stol.json` (plik tymczasowy i podmiana), zanim roześle zmianę, a klient bez serwera do `localStorage`. Wczytanie odtwarza komendy i porównuje skrót. Zapis, którego nie da się odtworzyć, idzie do `saves/stol.uszkodzony-N.json`, a gra zaczyna od listy scenariuszy.

## Budżety

| Co | Cel |
|---|---|
| `client.wasm` po gzip | do 700 KB |
| modele i tekstury na pierwszą scenę | do 2,5 MB |
| klatka na zintegrowanej karcie, 1440×900 | do 8 ms; całkiem odkryta mapa 32×32 z 20 figurkami do 10 ms |
| 200 symulowanych gier kampanii, `--release` | do 60 s na jednym rdzeniu |

## Testy

Zasady, poziomy i to, co musi być sprawdzone w każdym pakiecie, są w [testy.md](testy.md). Narzędzia:

- **Rdzeń:** zachowanie przez `Game.apply`, własności na losowych wejściach (`seed`, `std.Tape`), symulacje.
- **Zgodność:** ta sama lista komend w natywnym programie i w WASM daje ten sam skrót.
- **Obraz i pasek:** zapis wywołań GPU, HTML z widoku, zrzuty w Chromium.
- **Klient:** losowe gry na `testy/wszystko.json` (opowieść z każdym skutkiem) sprawdzają, że same zdarzenia prowadzą obraz do stanu po komendzie; kanał przechodzi wszystkie kolejności pięciu zdarzeń.
- **Gra w Chromium:** `node testy/gra.mjs` (z serwerem, bez niego, zerwania, agent, dwie karty), `node testy/zgodnosc.mjs dist` (50 nagranych gier w WASM), `node testy/ekrany.mjs [KATALOG]` (każdy ekran w pięciu rozmiarach: każdy widoczny przycisk dostaje dotknięcie w swoim środku, obszary na siebie nie nachodzą, karta próby mieści się bez przewijania, a słowa nie łamią się bez łącznika; do katalogu trafiają zrzuty). `node testy/budowanie.mjs` pilnuje, że nieudane budowanie mówi dlaczego i nie rusza poprzedniego `dist/`. Czekają na stan strony, nigdy na upływ czasu.
- **Serwer:** prawdziwy reaktor `pkg/http` z siecią, dyskiem i zegarem w pamięci, a na prawdziwym gnieździe `node testy/mcp.mjs`.
- **Scenariusz:** `blood run --release krypta.tools.scenario.main -- PLIK [--gry N] [--ziarno N] [--wyzwanie story|journey|trial]` drukuje uwagi, wynik przejść z `tests/<id>.json` obok pliku i raport, a z `--zagraj ZIARNO` przebieg jednej gry. `--napraw` szuka zepsutym przejściom innych ziaren. Kod wyjścia 1 to błędy i zepsute przejście, 2 gry, które utknęły albo się zapętliły.
- **Całość:** Chromium bez okna przechodzi pierwszą scenę na zbudowanym `dist/`, z serwerem i bez.
- **Dokumenty:** `node testy/dokumenty.mjs` pilnuje odnośników, umiejętności i pól w `TODO.md`.
