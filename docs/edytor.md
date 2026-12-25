# Edytor

**Cel.** Właściciel mówi „zbuduj mi grę o…”, a agent AI robi resztę sam: mapy, postacie, rozmowy, starcia, wyważenie, testy i publikację. Człowiek widzi to na żywo i może wejść w to samo ręcznie.

Z tego wynika jedna zasada: **edytor to lista operacji na dokumencie, a nie ekran**. Agent i przeglądarka wysyłają te same operacje do tego samego kodu. Nie ma czynności, którą da się zrobić tylko myszą, ani pola, do którego agent nie sięgnie.

## 1. Pojęcia

- **Szkic:** scenariusz w trakcie pisania. Zawsze ma poprawne typy, ale może mieć błędy treści: scenę, która woła nieistniejącą istotę, albo miejsce bez wejścia. Leży w `drafts/<id>.json` razem z przejściami i historią.
- **Zmiana (`Edit`):** jedna operacja na szkicu. Lista zmian z jednego wywołania wchodzi w całości albo wcale.
- **Wersja:** zaczyna się od 1 i rośnie o 1 z każdą przyjętą listą zmian, także z cofnięciem, ponowieniem i zapisem przejścia.
- **Przejście:** nagrana gra z oczekiwaniami, czyli test tej konkretnej gry ([testy.md](testy.md)).
- **Półka:** `scenarios/`, czyli to, co widać w menu. Trafia na nią tylko szkic bez błędów, który da się przejść i którego przejścia są zielone.

Pakiet `editor/` (`krypta.editor`) jest czysty jak rdzeń: bez plików, sieci i zegara. Dysk, kolejkę i rozsyłanie zmian ma `server/`.

## 2. Adresy

Adres to nazwy pól z JSON-a rozdzielone `/`. W liście elementów z identyfikatorem stoi identyfikator, a w liście bez identyfikatorów (kwestie, odpowiedzi, warunki, skutki) numer od 0 albo `-`, czyli nowy element na końcu. Pusty adres to cały scenariusz.

```
places/kruchta/units/straznik/at
scenes/odzwierny/nodes/pytanie/choices/1/then/do/-
walkthroughs/droga-ugody/steps/4/expect
```

Typ każdego adresu wynika z opisu języka (`krypta.core.Described`), więc zły adres dostaje odmowę z listą tego, co w tym miejscu jest, a zła wartość z tym, co wolno wpisać i w jakich granicach. Nowe pole w języku scenariuszy jest od razu dostępne w edytorze.

- `walkthroughs/<nazwa>` to przejście szkicu. Działają na nim te same zmiany co na scenariuszu.
- W jednej liście nie ma dwóch elementów o tym samym identyfikatorze. Zmiana albo plik, który by do tego doprowadził, dostaje odmowę.
- Rzecz ze znaku mapy ma adres jak każda inna, np. `places/mlyn/props/drzwi-5-3`. Pierwsza zmiana takiej rzeczy zamienia znak na podłogę i dopisuje ją do `props` pod tą samą nazwą.
- `id` scenariusza jest nazwą pliku, więc się nie zmienia. Do kopii służy `open_draft` z `from`.

## 3. Zmiany

| `type` | Pola | Co robi |
|---|---|---|
| `put` | `at`, `value`, `before?` | zastępuje element, pole albo całą listę, a gdy elementu jeszcze nie ma, dodaje go |
| `merge` | `at`, `value` | zmienia tylko podane pola; `null` przywraca wartość domyślną |
| `remove` | `at` | usuwa element listy albo przywraca pole do wartości domyślnej |
| `move` | `at`, `before?` | zmienia kolejność w tej samej liście |
| `rename` | `at`, `id` | zmienia identyfikator razem z odwołaniami w szkicu i w przejściach |
| `copy` | `at`, `id` | kopiuje element pod nowym, wolnym identyfikatorem |
| `paint` | `place`, `tile`, `shape` | maluje pola mapy |
| `resize` | `place`, `size`, `shift?` | zmienia rozmiar mapy i przesuwa wszystko, co na niej stoi |

**Kolejność.** Zmiany z jednego wywołania idą po kolei, a adres każdej liczy się po poprzednich. Błąd w którejkolwiek cofa całość i podaje jej numer (`edits[3]`).

**`put`.** Nowy element listy z identyfikatorami ma adres ze swoim identyfikatorem (`places/mlyn`), a pole `id` w wartości można pominąć; inne niż w adresie to odmowa. `before` to identyfikator albo numer elementu tej samej listy; bez niego nowy element trafia na koniec.

**`merge`** działa na obiekcie, także zagnieżdżonym; listy podmienia w całości. Puste pole opcjonalne powstaje, jeśli podano wszystko, co wymagane. Pole wymagane nie ma wartości domyślnej, więc `null` i `remove` dostają odmowę. W wariancie z polem `type` ten sam albo pominięty `type` zmienia jego pola, a inny dostaje odmowę: do zmiany rodzaju służy `put`.

**`rename`** zna odwołania z opisu języka, a nie z ręcznej listy.

- Istota, miejsce, scena, cel, zegar, zakończenie i wartość mają jedną nazwę w całym szkicu. Istota ze skutku `spawn` i cel z `add_goal` też mają adres (`scenes/alarm/do/0/unit`), a cel o tej samej nazwie w kilku scenach to ten sam cel.
- Węzeł jest nazwą w swojej scenie, a wejście w swoim miejscu, więc zmieniają się tylko odwołania, które prowadzą właśnie tam.
- Rzecz i strefa są nazwami w miejscu, ale odwołania miejsca nie podają. Gdy ta sama nazwa jest w kilku miejscach, zmieniają się tylko odwołania, których miejsce wynika ze sceny, a odpowiedź wymienia pozostałe.

**`copy`.** Istoty w kopii miejsca albo sceny dostają nowe nazwy (`straznik-2`), a odwołania w kopii wskazują na kopię. Nazwy lokalne (węzły, wejścia, rzeczy, strefy) i cele z `add_goal` zostają.

**`paint`.** `tile` to znak mapy: `#`, `.`, `~`, `o`, `%`, `+` albo `*`. `shape` to `{"type":"tiles","tiles":[[x,y],…]}`, `{"type":"rect","at":[x,y],"size":[w,h],"outline":true}` (bez `outline` pełny) albo `{"type":"line","from":[x,y],"to":[x,y]}`. Malowanie zawsze się wykonuje, a odpowiedź mówi, co stanęło w ścianie, które rzeczy ze znaków zniknęły i które odwołania przez to zawisły. Pole poza mapą to odmowa.

**`resize`.** Nowe pola są ścianą. Przesuwają się wejścia, rzeczy, istoty, strefy i pola w skutkach, których miejsce wynika ze sceny. Rzeczy ze znaków zmieniają nazwy razem z polem, wszystkie naraz, na zasadach `rename`. Pozostałe pola w skutkach i w krokach przejść nie są zgadywane: odpowiedź podaje ich adresy. Co wypadło poza mapę, zostaje na swoich współrzędnych i jest błędem w kontroli, więc nic nie znika po cichu.

**Usuwanie.** Usunięcie czegoś, do czego coś się odwołuje, jest dozwolone. Odpowiedź wymienia odwołania, które zawisły.

**Odpowiedź** zaczyna się od `Wersja 14 · błędy: 2 · uwagi: 1` i mówi tylko to, co nowe: zmienione adresy oraz błędy i uwagi, które przybyły albo zniknęły. Całą listę daje `check_draft`. Próbne wywołanie (`dry_run`) zwraca tę samą odpowiedź i niczego nie zapisuje.

**Historia** jest jedna i liniowa. Krok to jedno wywołanie, z autorem (`agent` albo `gracz`) i opisem: z pola `summary`, a bez niego ułożonym ze zmian (`dodano istotę Strażnik`, `5 zmian w miejscu Młyn`). Cofnięcie i ponowienie przesuwają wskaźnik i odtwarzają co do bajta scenariusz razem z przejściami; nowa zmiana ucina kroki za wskaźnikiem. Historia ze wskaźnikiem przeżywa restart serwera; najstarsze kroki odpadają, gdy przekroczy 200 kroków albo 4 MB.

**Dwie osoby naraz.** Wywołanie może podać `version`, którą widział autor. Bez niej liczy się stan bieżący. Gdy szkic poszedł dalej, zmiany wchodzą, o ile nie zderzają się z cudzymi. Zderzenie jest wtedy, gdy od tej wersji:

- zmienił się ten sam adres, adres nad nim albo pod nim;
- w liście bez identyfikatorów na tym adresie coś przybyło, ubyło albo zmieniło kolejność;
- miejsce, którego dotyczy zmiana, dostało nowy rozmiar, albo zmieniła się nazwa, do której zmiana się odwołuje.

Wtedy przychodzi odmowa z listą cudzych zmian. Tak samo, gdy historia nie sięga już podanej wersji. `undo_draft` z nieaktualną `version` zawsze dostaje odmowę, żeby nikt nie cofnął cudzej pracy przez przypadek.

## 4. Narzędzia agenta

| Narzędzie | Argumenty | Co daje |
|---|---|---|
| `mission_guide` | `topic?` | jak pisać: `scenario`, `catalog`, `rules`, `example`, `editor` (adresy, zmiany i kolejność pracy z przykładem) |
| `list_missions` | – | półka i szkice: identyfikator, tytuł, liczba błędów, czy szkic różni się od półki |
| `open_draft` | `id`, `title?`, `from?`, `mission?` | nowy szkic: pusty, z półki albo innego szkicu (`from`) lub z podanego JSON-a. Istniejący tylko otwiera, a z `from`, `mission` albo `title` dostaje wtedy odmowę |
| `read_draft` | `id`, `at?`, `as?`, `before_version?` | spis treści, element, mapa, drzewo rozmowy, odwołania albo historia (niżej) |
| `edit_draft` | `id`, `edits`, `version?`, `summary?`, `dry_run?` | wykonuje zmiany |
| `undo_draft` | `id`, `steps?`, `redo?`, `version?` | cofa albo ponawia |
| `picture` | `id`, `draft?`, `place`, `view?`, `around?` | obraz PNG miejsca: `plan` (domyślnie) z siatką współrzędnych albo `scene`, czyli widok z gry |
| `check_draft` | `id`, `games?`, `challenge?`, `seed?`, `replay?` | błędy i uwagi, przejścia i raport z próbnych gier; `games: 0` pomija gry, a `replay` zamiast raportu opisuje jedną grę bota o tym ziarnie |
| `play_draft` | `id`, `walkthrough?`, `setup?`, `start?`, `steps?`, `save_as?` | gra bez ruszania wspólnego stołu: dziennik, stan i dozwolone czynności na końcu |
| `publish_draft` | `id`, `overwrite?` | zapis na półkę i odświeżenie menu we wszystkich kartach |
| `delete_draft` | `id` | usuwa szkic |
| `withdraw_mission` | `id` | zdejmuje scenariusz z półki; zostaje jako szkic |
| `start_mission` | `id`, `draft?`, `seed?`, `challenge?`, `start?` | zaczyna grę na wspólnym stole, także ze szkicu bez błędów |

- `check_mission` i `save_mission` znikają: zastępuje je szkic.
- **Pusty szkic** ma `id`, tytuł (domyślnie równy `id`) i puste listy. Jego kontrola mówi, czego brakuje do pierwszej gry.
- **`as` w `read_draft`:** `contents` (spis treści, domyślnie bez `at`), `json` (domyślnie z `at`), `map` dla miejsca (legenda i współrzędne), `tree` dla sceny, `refs` (kto się odwołuje do elementu), `history` (20 ostatnich kroków, wcześniejsze przez `before_version`). `map` i `picture` działają dla każdego miejsca z poprawną mapą, także gdy reszta szkicu ma błędy.
- **`play_draft`** nie trzyma stanu: ta sama lista daje tę samą grę. Bez `setup` gra na ziarnie 0 i poziomie `journey`. Element `steps` to sama komenda albo krok przejścia z oczekiwaniami. `walkthrough` zaczyna od zapisanego przejścia i dokłada `steps` na jego końcu, więc długiej walki nie trzeba przysyłać od nowa. `start` to skutki, od których zaczyna się gra, np. fakty, dołączenie bohatera i podróż; dzięki nim późną scenę sprawdza się bez przechodzenia początku. Gdy krok dostanie nieoczekiwaną odmowę albo nie spełni oczekiwania, gra staje na nim, a odpowiedź podaje jego numer i stan przed nim. Zapis `save_as` powstaje tylko wtedy, gdy wszystko się udało, i zastępuje przejście o tej nazwie. Szkic z błędami dostaje odmowę z ich listą.
- **Kontrola liczy się dalej, a nie od nowa.** Po 45 s odpowiada tym, co ma, a następne wywołanie dla tej samej wersji i tych samych argumentów rusza od miejsca, w którym skończyło poprzednie. Dlatego i duża kampania dojdzie do 200 gier.
- **`publish_draft`** wymaga pełnej kontroli bieżącej wersji: bez błędów, z zielonymi przejściami, z 200 grami na poziomie `journey`, z których żadna nie utknęła ani się nie zapętliła, a co najmniej jedna nie skończyła się klęską. Jeśli kontroli brakuje, zaczyna ją albo prowadzi dalej, tak jak `check_draft`. Zapisuje najpierw `scenarios/tests/<id>.json`, a potem `scenarios/<id>.json`; szkic zostaje.
- Każda odpowiedź mieści się w 20 kB. Większa mówi, ile pominęła i jakim adresem o to poprosić. W `play_draft` pierwszeństwo mają stan i czynności na końcu, a potem ostatnie kroki dziennika.
- Odmowa mówi, co podać zamiast tego. Agent, który jej posłucha, ma następnym razem trafić.
- To samo bez podłączonego MCP: `blood run --release krypta.server.call.main -- NARZĘDZIE [JSON|@plik] [--obrazy KATALOG]` woła działający serwer, wypisuje tekst, a obrazy zapisuje do plików.

## 5. Obraz miejsca

Agent ma widzieć to, co buduje, bez przeglądarki i karty graficznej. Scena rysuje przez usługę `Gpu`, więc obok WebGL2 dostaje drugą, programową warstwę: ta sama plansza, figurki, kamera i światło, ten sam kod sceny. Wynik jest identyczny na każdej maszynie, dlatego służy też wzorcom obrazu w testach.

- `scene`: 1024×768, całe miejsce, wszystko odkryte i w swoim świetle.
- `plan`: rzut z góry z numerami kolumn i wierszy, ścianami, rzeczami, istotami, strefami i wejściami, w barwach czytelnych także w skali szarości.
- `around` (`[x, y]`) przybliża wycinek 11×11 pól wokół tego pola, w obu widokach.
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
- **`Zagraj`** zaczyna szkic na wspólnym stole od początku albo od otwartego miejsca (`start` z podróżą do niego). Gdy przy stole trwa gra, pyta raz. Z gry wraca się do szkicu tam, gdzie się skończyło.
- **`Sprawdź`** pokazuje to samo co `check_draft`: błędy, przejścia i raport z próbnych gier, z postępem.

Stany, które muszą być zaprojektowane: pusty szkic (co zrobić najpierw), wczytywanie, brak połączenia (zmiany czekają i nie giną), odmowa, konflikt wersji, szkic usunięty przez kogoś innego.

## 7. Bezpieczeństwo i granice

- Scenariusz w szkicu do 1 MB, z granicami jak w `review`; przejścia do 512 KB razem i 2000 kroków w jednym; historia osobno (rozdz. 3). Najwyżej 200 zmian w jednym wywołaniu i 100 szkiców. Żądanie HTTP ma ten sam limit 256 KB co reszta, więc duży scenariusz powstaje po kawałku.
- Identyfikator jest nazwą pliku: `a-z`, `0-9` i myślniki, do 60 znaków, bez wyjścia poza katalog i bez dowiązań na zewnątrz.
- Zapis jest niepodzielny, a uszkodzony szkic jest odkładany pod nową nazwą i nie ukrywa pozostałych.
- Tekst szkicu trafia na stronę wyłącznie przez `hud`, który go koduje.
- Kontrola i próbne gry idą krokami w kolejce serwera, tak jak dotąd, więc nie zatrzymują stołu.

## 8. Kiedy edytor jest gotowy

Agent, który zna tylko narzędzia i umiejętność `build-game`, dostaje jedno zdanie, np. „zbuduj mi krótką grę o młynarzu, który nie chce oddać klucza”, i bez pytania człowieka kończy z grą na półce: trzy miejsca, rozmowa z konsekwencją, starcie w granicach wyważenia, dwa zakończenia i zielone przejścia. Zapis tych wywołań jest testem w CI.
