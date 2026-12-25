# Testy

Gra ma być produkcyjna: testy są jej częścią, a nie dodatkiem. Każda funkcja silnika ma test, który mówi, że działa, i dowód, że ten test umie zauważyć jej brak.

## Zasady

1. **Test woła kod tak jak jego użytkownik** i sprawdza to, co ten zobaczy: zdarzenie, wiersz dziennika, HTML, bajty na gnieździe. Stan wewnętrzny tylko wtedy, gdy nie da się go zobaczyć inaczej.
2. **Najpierw pada, potem przechodzi.** Poprawka błędu zaczyna się od testu, który ten błąd odtwarza.
3. **Test, który nie umie paść, nic nie jest wart.** Po napisaniu zepsuj warunek, którego pilnuje, i sprawdź, że pada. W PR-ze wypisz zepsucia i testy, które padły.
4. **Wynik nie zależy od maszyny.** Ziarno, zegar, sieć i dysk są podstawione. Nie ma czekania „na oko”, powtarzania aż przejdzie ani progu w milisekundach, którego nie przeżyje zajęty komputer. Czas mierzy się osobno: `blood bench` albo wypisany pomiar.
5. **Nie ma testów wyłączonych.** Test niestabilny to usterka P1: naprawia się go albo to, co wykrył.
6. **Listy pochodzą z typów.** Gdy test ma objąć wszystkie warianty, bierze je z `@derive(std.Variants)`, z opisu języka scenariuszy albo z wyczerpującego `match`, żeby nowy wariant sam się o siebie upomniał.
7. **Losowe dane tam, gdzie wejście jest otwarte:** dekodery, `review`, `Game.apply`, `Desk.handle`, protokół. Test wypisuje ziarno, a znaleziony przypadek zostaje jako zwykły test.

Nazwa testu to zdanie po polsku o zachowaniu: `test "beczka wybucha i zapala sąsiednie pola"`.

## Poziomy

| Poziom | Gdzie | Co daje | Kiedy |
|---|---|---|---|
| zachowania | `*_tests.blood` obok kodu | jedna reguła, jeden ekran, jedna odmowa | `blood test -k` przy pracy, całość przed PR-em i w CI |
| własności | `*_tests.blood` z `seed: u64`, `std.Tape`, `pkg/verify` | niezmienniki na tysiącach losowych gier i wejść | jw.; w nocy więcej ziaren |
| symulacje | `krypta.core.Report`, `krypta.tools.scenario` | scenariusz da się przejść, starcia są wyważone, nic nie grzęźnie | przy każdej zmianie scenariusza i w CI |
| poligon | `poligon/` | każda funkcja silnika użyta i sprawdzona w jednym świecie | CI |
| przejścia | `scenarios/tests/`, `poligon/tests/` | nagrane gry z oczekiwaniami po krokach | CI |
| serwer | `server/*_tests.blood` (reaktor w pamięci), `node testy/mcp.mjs` (prawdziwe gniazdo) | protokół, granice, wiele kart, agent, restart | CI |
| przeglądarka | `testy/` (Chromium bez okna) | gra od ekranu startowego do zakończenia, zgodność WASM z programem natywnym, zrzuty | CI |
| nocne | `.github/workflows/nocne.yml` | to, na co PR nie ma czasu (niżej) | raz na dobę |

Jeden test ma na CI limit 30 s, a CI jest 2-3 razy wolniejsze: test powyżej 8 s u siebie rozbij (`blood test --slowest 10`).

## Co musi być sprawdzone w pakiecie

| Pakiet | Zawsze prawdziwe |
|---|---|
| `core` | ta sama lista komend daje ten sam skrót; odmowa nie zmienia stanu; każda podpowiedziana czynność się udaje; rachunek na karcie zgadza się z rzutem; drużyna nie dowiaduje się niczego o tym, czego nie widzi; scenariusz bez błędów w `review` nie wywraca gry |
| `desk`, `hud` | dowolny ciąg zdarzeń nie wywraca stołu; każdy przycisk na ekranie coś robi albo mówi, dlaczego nie; HTML nie zawiera niczego z tekstu scenariusza bez kodowania |
| `stage` | każda rzecz, figurka i efekt rysuje się bez użycia nieistniejącego zasobu; utrata kontekstu grafiki niczego nie psuje; klatka spoczynkowa nie alokuje |
| `sound` | każdy efekt ma równą głośność, gładkie końce i jest powtarzalny |
| `server` | żadne żądanie nie wywraca programu ani nie zajmuje nieograniczonej pamięci; stan na dysku jest zawsze cały; każda karta dochodzi do tego samego skrótu |
| `client` | po odtworzeniu zdarzeń ekran zgadza się z widokiem stanu; zerwanie w dowolnej chwili kończy się powrotem do gry |
| `editor` | dowolny ciąg zmian da się cofnąć co do bajta; każdy szkic, który przeszedł kontrolę, da się zagrać; każde pole języka scenariuszy da się zmienić |

## Poligon

`poligon/poligon.json` to scenariusz, który używa **wszystkiego**, co potrafi silnik. Gra się w niego jak w zwykłą misję, więc ten sam świat służy testom, człowiekowi, który chce coś obejrzeć, i agentowi, który szuka działającego przykładu.

Środek to bezpieczny plac, z którego schody prowadzą do stanowisk. Stanowisko to jedno miejsce i jeden temat, a tablica przy wejściu mówi, co zrobić i co ma się stać, najwyżej w trzech zdaniach. Dalsze napisy stoją przy poszczególnych ćwiczeniach. Pilnuje tego `poligon/contract_tests.blood`.

| Miejsce | Co sprawdza |
|---|---|
| `plac` | nocleg, wybór i zmiana talentu, rozmowa z towarzyszem, powrót po klęsce, drogi do stanowisk |
| `rzeczy` | wszystkie rodzaje rzeczy w każdym stanie, wszystkie czasowniki, zamki, wyważanie, rzeczy ukryte |
| `ogien` | ciemność, znicze, pochodnie, oliwa, pajęczyna, łańcuch ognia, wybuch beczki, linka przepalona ogniem, hałas, kamyk, nasłuchujący |
| `walka` | wszystkie istoty (wieśniak także po stronie wrogów), postawy i ataki, czar, zapowiedziany cios, osaczenie, osłona, odpychanie, pomoc, powalenie i podniesienie, okazyjny atak, odwrót, zgubiony trop, poddanie, postój po walce |
| `rozmowa` | każde pole węzła, kwestii i odpowiedzi, trzy wyniki próby, stawki, tematy, odpowiedź zamknięta z powodem |
| `skutki` | dźwignia na każdy skutek; komendy mistrza gry (`direct`) i oddanie postaci (`control`) |
| `warunki` | napis na każdy warunek: raz prawdziwy, raz fałszywy; do `round` i `no_foes` jeden śpiący wróg, którego da się obudzić |
| `talenty` | zadanie na każdy talent; miejsce jest bezpieczne, więc talenty wybiera się i zmienia od razu, a przeciwnika wzywa gong na arenie za drzwiami |
| `konce` | zakończenia, każde z epilogiem zależnym od faktów |

Dwóch rzeczy nie da się mieć w jednym pliku, więc dostają małe pliki obok: `bez-zakonczen.json` (wygrywa się celami) i `bez-obozu.json` (klęska kończy opowieść).

**Gdzie dopisać nową funkcję.** Skutek dostaje dźwignię w `skutki`, warunek napis w `warunki` z odpowiedzią TAK i NIE, talent napis w `talenty`, rodzaj rzeczy miejsce w `rzeczy`, a istota salę w `walka` z własnym wejściem. Z pierwszego wejścia nie może być widać żadnego wroga, choćby drzwi zostały otwarte: inaczej kto wraca z placu albo budzi się po klęsce, od razu wpada w walkę. Pilnuje tego test umowy. Pole miejsca, np. nastrój, dostaje to stanowisko, na którym widać różnicę. Test sam podaje nazwę tego, czego jeszcze brakuje.

**Nazwa przejścia poligonu zaczyna się od stanowiska:** `ogien-lancuch`, `walka-oslona`, `talenty-linka`. To umowa: test w przeglądarce robi z niej zrzut każdego stanowiska. Przejście zaczyna się od `start` z podróżą na stanowisko, często na wejście tuż przy ćwiczeniu, i mówi o regule, a nie o wyniku kości. Sam wiersz dziennika to za mało, gdy reguła coś zmienia: następny krok pokazuje skutek (odmowa ruchu, zwolnione pole, `down`), a czego krokiem nie widać, np. zużytej reakcji, tego pilnuje tabela w `coverage_tests.blood`. W walce, której przebieg ma znaczenie, wrogami gra samo przejście (`control`, `enemies`, `agent`), a dopiero potem ktoś ich budzi. Kolejność w pliku też coś znaczy: najpierw stoi przejście, które funkcję sprawdza, a potem te, które jej tylko używają. Dlatego skutki idą przed stanowiskami, które mają je w `start`.

**Przejścia** (`poligon/tests/poligon.json`, lista elementów typu `krypta.core.Walkthrough`) to nagrane gry: `name`, `setup`, `steps` i na końcu ewentualnie `ending`. `setup` ma oprócz ziarna i wyzwania listę `start`: skutki, od których zaczyna się gra, np. podróż do stanowiska i potrzebne fakty. Wykonują się zamiast momentu `start`, a `enter` nadchodzi raz, w miejscu, w którym drużyna po nich stoi. `start` jest częścią `Setup`, więc działa tak samo w przejściu, na wspólnym stole, w zapisie i w przeglądarce.

Krok to `do` (komenda) i oczekiwania:

| Pole kroku | Znaczenie |
|---|---|
| `expect`, `unless` | warunki (`Cond`), które po kroku zachodzą albo nie |
| `log` | kawałki tekstu, które muszą paść w dzienniku mistrza gry z tego kroku, każdy w jednym wierszu |
| `events` | rodzaje zdarzeń, które muszą zajść, np. `controlled`; potrzebne tam, gdzie dziennik milczy |
| `refused` | komenda ma dostać odmowę z tym kawałkiem powodu; krok nie ma wtedy innych oczekiwań |

Bez `refused` każda odmowa to niespełnione oczekiwanie. Otwarcie gry nie ma własnego kroku, więc `log` i `events` pierwszego kroku obejmują także je. Pole `ending` sprawdza się po ostatnim kroku. Granice: 2000 kroków, po 20 oczekiwań jednego rodzaju, tekst do 400 znaków, plik do 512 KB.

```json
{"name": "nocleg", "setup": {"seed": 3, "start": [{"type": "travel", "place": "plac"}, {"type": "milestone"}]}, "steps": [
  {"do": {"type": "act", "action": {"type": "learn", "hero": "bran", "talent": "guard"}}, "events": ["learned"]},
  {"do": {"type": "act", "action": {"type": "rest", "long": true}}, "log": ["Nocleg:"], "expect": [{"type": "at", "place": "plac"}]}
]}
```

`review_walks` sprawdza przejścia bez grania: nazwy w oczekiwaniach i w komendach, które nie mają dostać odmowy, puste teksty, rodzaje zdarzeń i `start`. `Walkthrough.play(world)` gra i staje na pierwszym kroku, który nie spełnił oczekiwań. Oddaje dane, a nie tekst: numer kroku, każde niespełnione oczekiwanie, dziennik i zdarzenia kroku, krok, w którym to, czego brakuje, zdarzyło się ostatnio, i stan sprzed kroku. Słowami opisuje to `Stumble.text`.

Oczekiwania mówią o zachowaniu, więc przejście przeżywa zmianę, która tylko przestawia kości. `krypta.tools.scenario PLIK` gra też `tests/<id>.json` obok pliku, jeśli jest, a zepsute przejście kończy kodem 1. Z `--napraw` dla każdego zepsutego szuka w ziarnach 0-999 pierwszego, które spełnia oczekiwania, i podmienia w pliku same ziarna. Gdy choć jednemu żadne nie pasuje, nie zapisuje niczego i kończy kodem 1: zmieniło się zachowanie i trzeba na nie spojrzeć. Ten sam format mają przejścia kampanii i gier budowanych w edytorze.

**Pokrycie.** Lista typów, wariantów i pól pochodzi z opisu języka scenariuszy (`krypta.core.Described`), a zdarzeń, czynności i talentów z ich typów. Co zaszło, mówi zapis w rdzeniu (`krypta.core.Trace`): momenty, które ruszyły, wykonane skutki, wynik każdego sprawdzonego warunku, komendy, czynności i czasowniki bez odmowy, reguły talentów, które coś zmieniły, i zdarzenia. Z samego dziennika nie da się tego odczytać: `set` nie zostawia zdarzenia, a „Lekki krok” widać tylko po tym, że hałasu nie ma. Zapis jest wyłączony w zwykłej grze i nie zmienia stanu ani skrótu; włącza go wykonanie przejścia. Co się w nim liczy:

- **moment**, gdy ruszyła na niego choć jedna scena;
- **skutek**, gdy coś zmienił albo zostawił w dzienniku: `light` na nieznanym zniczu nie zaszedł;
- **komenda, czynność i czasownik**, gdy nie było odmowy;
- **talent**, gdy bez niego ta sama komenda skończyłaby się inaczej: „Z cienia” przy zwykłym trafieniu, a nie przy naturalnej 20, a „Linka” dopiero wtedy, gdy ktoś w nią wejdzie;
- **warunek**, po każdym kroku: liczą się wszystkie, które stoją w scenariuszu, i te z celów dodanych w grze. W trakcie kroku nikt ich nie zapisuje, bo stan w połowie komendy nie jest niczym, na co mógłby spojrzeć gracz.

Braki liczy `Book.gaps(pliki, zapisy)`, a słowami podaje `Gaps.text`. Listy wariantów pochodzą z typów, więc nowy wariant, pole, warunek albo zdarzenie sam trafia na listę braków.

Test wymaga trzech rzeczy i wymienia braki po nazwie:

1. każdy wariant, który scenariusz może mieć, i każde pole z wartością inną niż domyślna jest w plikach poligonu (`side: party` jest zakazane, więc się nie liczy);
2. każdy moment, skutek, czasownik, czynność, komenda, talent i zdarzenie naprawdę zaszły w którymś przejściu, a każdy warunek był raz prawdziwy i raz fałszywy;
3. krok, w którym coś zaszło po raz pierwszy, ma oczekiwanie, a pierwsze wystąpienie zdarzenia, którego dziennik nie opisuje, stoi w `events`. Pierwszeństwo wynika z kolejności przejść w pliku. Przewidziana odmowa nie jest tu oczekiwaniem, a zakończenie jest oczekiwaniem ostatniego kroku.

Test to `poligon/coverage_tests.blood`; każde stanowisko ma w nim też własny test, żeby zepsuta reguła wskazała miejsce. Trzeci warunek pilnuje, że ktoś na to spojrzał, a nie że spojrzał dobrze. Tego, czy oczekiwania coś łapią, pilnują nocne mutacje.

**W przeglądarce** ten sam poligon przechodzi `testy/`: sterownik zaczyna przejścia przez `start_mission` z `start` i odgrywa je przez MCP przy otwartej karcie, robi zrzut każdego stanowiska i sprawdza, że żadne zdarzenie widziane przez drużynę nie przeszło bez obsługi, a w konsoli nie ma błędów.

**Żeby zagrać samemu:** `KRYPTA_SHELF=poligon blood run --release krypta.server.main` bierze scenariusze z tego katalogu zamiast ze `scenarios/`. Agent zaczyna od razu na stanowisku: `start_mission` z `id: poligon` i `start: [{"type": "travel", "place": "ogien"}]`.

## Nocne sprawdzenia

- `blood test --release`, `--guard=underflow`, `--asan`, `--ubsan`: ten sam zestaw w trybach, których nie ma w PR-ze.
- Testy z ziarnem na setkach ziaren (`--seeds`) i losowe wejścia dekoderów (`--fuzz`).
- 2000 gier botów każdego scenariusza na każdym poziomie wyzwania.
- Mutacje: narzędzie psuje kod w losowych miejscach i liczy, ile zepsuć zauważyły testy. Przeżyta mutacja w `core`, `server` albo `editor` to brakujący test.

Czerwona noc zakłada zgłoszenie z ziarnem albo miejscem, od którego można zacząć.
