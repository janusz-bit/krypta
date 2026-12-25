# Edytor

**Cel.** Właściciel mówi „zbuduj mi grę o…”, a agent AI robi resztę sam: mapy, postacie, rozmowy, starcia, wyważenie, testy i publikację. Człowiek widzi to na żywo i może wejść w to samo ręcznie.

Z tego wynika jedna zasada: **edytor to lista operacji na dokumencie, a nie ekran**. Agent i przeglądarka wysyłają te same operacje do tego samego kodu. Nie ma czynności, którą da się zrobić tylko myszą, ani pola, do którego agent nie sięgnie.

## 1. Pojęcia

- **Szkic:** scenariusz w trakcie pisania. Zawsze ma poprawne typy, ale może mieć błędy treści: scenę, która woła nieistniejącą istotę, albo miejsce bez wejścia. Leży w `drafts/<id>.json` razem z przejściami i historią.
- **Zmiana (`Edit`):** jedna operacja na szkicu. Lista zmian z jednego wywołania wchodzi w całości albo wcale.
- **Wersja:** rośnie o 1 z każdą przyjętą listą zmian, także z cofnięciem.
- **Przejście:** nagrana gra z oczekiwaniami, czyli test tej konkretnej gry ([testy.md](testy.md)).
- **Półka:** `scenarios/`, czyli to, co widać w menu. Trafia na nią tylko szkic bez błędów, który da się przejść i którego przejścia są zielone.

Pakiet `editor/` (`krypta.editor`) jest czysty jak rdzeń: bez plików, sieci i zegara. Dysk, kolejkę i rozsyłanie zmian ma `server/`.

## 2. Adresy

Adres to nazwy pól z JSON-a rozdzielone `/`. W liście elementów z identyfikatorem stoi identyfikator, a w liście bez identyfikatorów (kwestie, odpowiedzi, warunki, skutki) numer od 0. Pusty adres to cały scenariusz.

```
places/kruchta/units/straznik/at
scenes/odzwierny/nodes/pytanie/choices/1/then/do/0
```

Typ każdego adresu wynika z opisu języka (`krypta.core.Described`), więc zły adres dostaje odmowę z listą tego, co w tym miejscu jest, a zła wartość z tym, co wolno wpisać i w jakich granicach. Nowe pole w języku scenariuszy jest od razu dostępne w edytorze.

## 3. Zmiany

| `type` | Pola | Co robi |
|---|---|---|
| `put` | `at`, `value`, `before?` | wstawia element albo zastępuje istniejący w całości; nowy trafia na koniec listy albo przed `before` |
| `merge` | `at`, `value` | zmienia tylko podane pola; `null` przywraca wartość domyślną |
| `remove` | `at` | usuwa element listy albo przywraca pole do wartości domyślnej |
| `move` | `at`, `before` | zmienia kolejność; puste `before` przenosi na koniec |
| `rename` | `at`, `id` | zmienia identyfikator razem ze wszystkimi odwołaniami w szkicu i w przejściach |
| `copy` | `at`, `id` | kopiuje element pod nowym identyfikatorem; identyfikatory w środku, które muszą być jedyne, dostają nowe nazwy, a odwołania w kopii wskazują na kopię |
| `paint` | `place`, `tile`, `shape`, `outline?` | maluje pola mapy; `shape` to lista pól, prostokąt albo linia |
| `resize` | `place`, `size`, `shift?` | zmienia rozmiar mapy i przesuwa wszystko, co na niej stoi, także pola w skutkach scen tego miejsca |

- Usunięcie czegoś, do czego coś się odwołuje, jest dozwolone. Odpowiedź wymienia odwołania, które zawisły.
- `paint` nie przykrywa po cichu rzeczy ani istot: mówi, co stoi na polach, które stały się ścianą.
- Próbne wywołanie (`dry_run`) zwraca tę samą odpowiedź i niczego nie zapisuje.

**Odpowiedź** mówi tylko to, co nowe: wersję, zmienione adresy, błędy i uwagi, które przybyły, i te, które zniknęły, a na końcu ich liczbę. Całą listę daje `check_draft`.

**Cofanie.** Historia jest jedna i liniowa: krok to jedno wywołanie, z autorem (`agent` albo `gracz`) i opisem. Cofnięcie odtwarza szkic co do bajta. Historia przeżywa restart serwera; najstarsze kroki odpadają, gdy przekroczy 200 kroków albo 4 MB.

**Dwie osoby naraz.** Wywołanie może podać `version`, którą widział autor. Gdy szkic poszedł dalej, a zmiany dotykają tych samych adresów, przychodzi odmowa z listą cudzych zmian; gdy innych, zmiany wchodzą. Bez `version` liczy się stan bieżący.

## 4. Narzędzia agenta

| Narzędzie | Argumenty | Co daje |
|---|---|---|
| `mission_guide` | `topic?` | jak pisać: `scenario`, `catalog`, `rules`, `example`, `editor` (adresy, zmiany i kolejność pracy z przykładem) |
| `list_missions` | – | półka i szkice: identyfikator, tytuł, liczba błędów, czy szkic różni się od półki |
| `open_draft` | `id`, `title?`, `from?`, `mission?` | nowy pusty szkic, kopia scenariusza z półki albo z podanego JSON-a; istniejący tylko otwiera. Odpowiada spisem treści |
| `read_draft` | `id`, `at?`, `as?` | spis treści, element jako JSON, mapa miejsca z legendą i współrzędnymi, drzewo rozmowy, lista odwołań do elementu, historia |
| `edit_draft` | `id`, `edits`, `version?`, `dry_run?` | wykonuje zmiany |
| `undo_draft` | `id`, `steps?`, `redo?` | cofa albo ponawia |
| `picture` | `draft` albo `mission`, `place`, `view?`, `around?` | obraz PNG miejsca: `plan` z siatką współrzędnych albo `scene`, czyli widok z gry |
| `check_draft` | `id`, `games?`, `challenge?`, `seed?` | błędy i uwagi, przejścia, próbne gry botów z raportem |
| `play_draft` | `id`, `setup?`, `start?`, `steps`, `save_as?` | gra od początku podaną listą komend, bez ruszania wspólnego stołu: dziennik, stan i dozwolone czynności na końcu. `save_as` zapisuje ją jako przejście |
| `publish_draft` | `id`, `overwrite?` | kontrola jak w `check_draft`, zapis na półkę i odświeżenie menu we wszystkich kartach |
| `delete_draft` | `id` | usuwa szkic |
| `withdraw_mission` | `id` | zdejmuje scenariusz z półki; zostaje jako szkic |
| `start_mission` | `id`, `draft?`, … | zaczyna grę na wspólnym stole, także ze szkicu bez błędów |

- `check_mission` i `save_mission` znikają: zastępuje je szkic. Cały gotowy JSON wchodzi przez `open_draft` z `mission`.
- `play_draft` nie trzyma stanu: agent wydłuża listę komend, a to samo ziarno daje tę samą grę. Późną scenę sprawdza się bez przechodzenia początku: `start` to skutki wykonane przed pierwszym krokiem, np. fakty, dołączenie bohatera i podróż.
- Każda odpowiedź mieści się w 20 kB. Większa mówi, ile pominęła i jakim adresem o to poprosić.
- Odmowa mówi, co podać zamiast tego. Agent, który jej posłucha, ma następnym razem trafić.
- To samo bez podłączonego MCP: `blood run --release krypta.server.call.main -- NARZĘDZIE [JSON|@plik] [--obrazy KATALOG]` woła działający serwer, wypisuje tekst, a obrazy zapisuje do plików.

## 5. Obraz miejsca

Agent ma widzieć to, co buduje, bez przeglądarki i karty graficznej. Scena rysuje przez usługę `Gpu`, więc obok WebGL2 dostaje drugą, programową warstwę: ta sama plansza, figurki, kamera i światło, ten sam kod sceny. Wynik jest identyczny na każdej maszynie, dlatego służy też wzorcom obrazu w testach.

- `scene`: 1024×768, całe miejsce albo wycinek wokół pola, wszystko odkryte i w swoim świetle.
- `plan`: rzut z góry z numerami kolumn i wierszy, ścianami, rzeczami, istotami, strefami i wejściami, w barwach czytelnych także w skali szarości.
- Obraz powstaje poniżej 2 s w wydaniu i ma poniżej 700 kB. Obok zawsze idzie tekst: co stoi na którym polu.

## 6. Edytor w przeglądarce

Otwiera go `Edytor` na ekranie początkowym, tylko z serwerem. Wygląd, przyciski, fokus i dostępność jak w [interfejs.md](interfejs.md); poniżej to, co nowe.

**Lista.** Szkice z tytułem, stanem (`błędy: 2`, `gotowy`, `na półce`) i czynnościami `Otwórz`, `Kopia`, `Usuń`, a nad nimi `Nowy szkic` i `Otwórz z półki`. Usunięcie pyta raz.

**Szkic od 1024 px:**

| Obszar | Co w nim jest |
|---|---|
| góra | `Wyjdź`, tytuł, `Wersja 14 · błędy: 2`, `Cofnij`, `Ponów`, `Sprawdź`, `Zagraj`, główny `Na półkę` |
| lewa kolumna, 280 px | zakładki `Miejsca`, `Opowieść`, `Drużyna`, `Świat`; w każdej lista z liczbą błędów przy elemencie i `Dodaj` |
| środek | miejsce w 3D, w pełni widoczne, z siatką; w `Opowieści` scena jako wcięte drzewo |
| prawa kolumna, 340 px | formularz zaznaczonego elementu |
| dół | `Uwagi` i `Historia`; kliknięcie prowadzi do elementu |

Poniżej 1024 px jest jeden obszar naraz i zakładki na dole.

- **Formularz powstaje z opisu języka:** podpis, pole właściwe dla typu, wyjaśnienie z komentarza, licznik znaków albo zakres i błąd przy tym polu, którego dotyczy. Identyfikator, który na coś wskazuje, wybiera się z listy z podglądem. Dzięki temu formularz ma każde pole języka, a nie tylko te, o których ktoś pamiętał.
- **Narzędzia mapy:** `Zaznacz` (V), `Podłoga` (1), `Ściana` (2), `Gruz` (3), `Rzecz` (4), `Istota` (5), `Strefa` (6), `Wejście` (7). Przeciągnięcie maluje prostokąt, z Shiftem samą obwódkę; zaznaczony element przesuwa się przeciągnięciem. Klawiatura: strzałki prowadzą kursor, Enter stawia albo zaznacza, Delete usuwa, Ctrl+Z i Ctrl+Shift+Z cofają i ponawiają.
- **Praca agenta na żywo:** zmieniony element dostaje na chwilę obwódkę, a `Historia` wiersz `Agent: dodał istotę Strażnik`. Formularz, w którym ktoś pisze, nie traci fokusu ani wpisanego tekstu; gdy zmieniło się to samo pole, widać obie wersje i wybór.
- **`Zagraj`** zaczyna szkic na wspólnym stole od początku albo od otwartego miejsca. Gdy przy stole trwa gra, pyta raz. Z gry wraca się do szkicu tam, gdzie się skończyło.
- **`Sprawdź`** pokazuje to samo co `check_draft`: błędy, przejścia i raport z próbnych gier, z postępem.

Stany, które muszą być zaprojektowane: pusty szkic (co zrobić najpierw), wczytywanie, brak połączenia (zmiany czekają i nie giną), odmowa, konflikt wersji, szkic usunięty przez kogoś innego.

## 7. Bezpieczeństwo i granice

- Szkic do 1 MB, 200 scen i pozostałe granice jak w `review`; najwyżej 200 zmian w jednym wywołaniu; najwyżej 100 szkiców. Żądanie HTTP ma ten sam limit 256 KB co reszta, więc duży scenariusz powstaje po kawałku.
- Identyfikator jest nazwą pliku: `a-z`, `0-9` i myślniki, do 60 znaków, bez wyjścia poza katalog i bez dowiązań na zewnątrz.
- Zapis jest niepodzielny, a uszkodzony szkic jest odkładany pod nową nazwą i nie ukrywa pozostałych.
- Tekst szkicu trafia na stronę wyłącznie przez `hud`, który go koduje.
- Kontrola i próbne gry idą krokami w kolejce serwera, tak jak dotąd, więc nie zatrzymują stołu.

## 8. Kiedy edytor jest gotowy

Agent, który zna tylko narzędzia i umiejętność `build-game`, dostaje jedno zdanie, np. „zbuduj mi krótką grę o młynarzu, który nie chce oddać klucza”, i bez pytania człowieka kończy z grą na półce: trzy miejsca, rozmowa z konsekwencją, starcie w granicach wyważenia, dwa zakończenia i zielone przejścia. Zapis tych wywołań jest testem w CI.
