# Zasady

Specyfikacja rdzenia (`core/`). Gdy kod i ten dokument się różnią, popraw jedno z nich w tym samym PR-ze.
Odległości są w polach, a skos liczy się jak jedno pole. Reguły działają tak samo na drużynę i na wrogów, chyba że napisano inaczej.
Drużyna to tylko bohaterowie scenariusza. Istota z listy miejsca albo ze skutku `spawn` nie może mieć strony `party`; kto pomaga drużynie bez gracza, jest postronny (`others`).

## 1. Rozstrzyganie

`k20 + premia + okoliczności ≥ próg`. Naturalna 1 zawsze przegrywa, naturalna 20 zawsze wygrywa. Kod: `core/check.blood`.

- **Okoliczności** to liczby z nazwą: ±2 zwykła, ±4 mocna. Sumują się. Ta sama lista zasila rzut i podpowiedź przed rzutem.
- **Sukces z kosztem:** zabrakło najwyżej 5 i sytuacja przewiduje cenę (rozmowa z polem `cost`, zamek, wyważanie). Ciosy nie mają kosztu.
- **Iskra:** dwa rzuty, liczy się lepszy. Wydaje się ją przed rzutem. Drużyna ma najwyżej 3. Porażka w próbie poza walką daje iskrę.
- **Cechy** działają w każdym filarze:

| Cecha | Walka | Teren | Rozmowa |
|---|---|---|---|
| krzepa | odpychanie, obrona przed czarem | wyważanie, płyty grobowców | postawienie się, groźba |
| zwinność | unikanie odepchnięcia | zamki, linki, szczeliny | zręczna sztuczka przy rozmówcy |
| wiedza | rozpoznanie wroga | inskrypcje, pieczęcie | rozmowa z umarłymi, kronika |
| słowo | rozkaz, wezwanie do odstąpienia (sceny) | uspokojenie osoby pod opieką | przekonywanie, kłamstwo |
| czujność | inicjatywa | ukryte rzeczy, ślady | rozpoznanie intencji |

- **Pomoc w próbie poza walką:** towarzysz z najwyższą premią w tej cesze (co najmniej +2) daje rzucającemu +2, jeśli jest przytomny i w pobliżu (do 6 pól; w bezpiecznym miejscu zawsze). Nie pomaga bohater, którego wartość złamano więcej razy, niż uszanowano; podpowiedź mówi wtedy „Bran nie pomaga: ” i treść wspomnienia.

## 2. Światło i wzrok

- Wzrok blokują ściany i zamknięte drzwi. Skrzynie, beczki i ogień go nie blokują.
- Źródła światła: pochodnia bohatera 5, znicz 5, ogień 4, wszystkie w linii wzroku. Pochodnia leżącego pali się dalej. W miejscu bez `dark` jasno jest wszędzie.
- Pole **widać**, gdy bohater ma je w linii wzroku i jest oświetlone albo leży najwyżej 2 pola od niego. Pole raz widziane zostaje zapamiętane.
- Istotę widać na tych samych warunkach. Drużyna zna tylko istoty, które widzi. Walczący wrogowie widzą bohaterów tak samo i dzielą się tą wiedzą; gdy wszyscy stracą drużynę z oczu, idą tam, gdzie ją ostatnio widzieli, a potem na posterunek.
- O niewidzianej istocie i nieznanej rzeczy odmowa mówi to samo, co o nieistniejącej.
- Niewidziana istota nie ma imienia. Strzał z ciemności widać jako „Ktoś z ciemności”, a zapowiedziane pola bez sprawcy.
- **Czuwający** i **nasłuchujący** wróg zauważa bohatera w linii wzroku do 12 pól, jeśli bohater stoi w świetle, a do 2 pól zawsze. **Śpiący** nie widzi nic.
- Kto zauważy drużynę, podnosi alarm: wrogowie do 5 pól w jego linii wzroku też ruszają do walki, śpiący również. Alarm przechodzi dalej łańcuchem. Podnosi go w tej jednej chwili każdy, kto zaczyna walczyć: zauważył, oberwał albo został poderwany przez scenę.
- Zauważenie przez drużynę nowej wrogiej istoty przerywa ruch na pierwszym polu, na którym można stanąć. Nowa to także ta, która wyszła zza rogu ponownie. Tak samo przerywa ruch początek walki, a rozmowa zatrzymuje go od razu, choćby na cudzym polu. Niewykorzystany ruch zostaje.
- Rzeczy z `hidden` odsłaniają się same, gdy przytomny bohater widzi ich pole (w świetle albo do 2 pól), najdalej z 5 pól, i `10 + czujność ≥ hidden`. Ukryte drzwi, które ktoś otworzył, odkrywa każdy, kto zobaczy przejście.

## 3. Hałas

Hałas ma miejsce i siłę. Wróg słyszy go, gdy `odległość + 3 (jeśli dzieli ich ściana albo zamknięte drzwi) ≤ siła`.

| Źródło | Siła |
|---|---|
| krok jednego bohatera / drużyny razem (dwoje i więcej) | 1 / 3 |
| krok po gruzie | +2 |
| otwarcie drzwi (także przez wroga), pociągnięcie dźwigni | 2 |
| nieudany albo okupiony zamek | 4 |
| kamyk, przepchnięcie skrzyń, odsunięcie płyty | 5 |
| cios wręcz / strzał | 6 / 3 |
| wyważanie | 8 |
| Roztrzaskanie | 12 |

Hałas rzeczy powstaje na jej polu, a skrzyń tam, dokąd wjechały. Samotny prowadzący stąpa jak jeden bohater.

Śpiący i czuwający, którzy usłyszą, zaczynają **nasłuchiwać** i idą w stronę hałasu. Kogo obudził krok tuż obok, ten od razu widzi drużynę według rozdz. 2. Po dojściu, albo gdy bliżej podejść się nie da, czekają jedną chwilę, wracają na posterunek i czuwają. Nowy hałas zmienia cel. Walczących i poddanych hałas nie obchodzi, a własny nikogo nie odciąga.

**Kto usłyszy**, podpowiedź mówi tylko o wrogach, których drużyna widzi, i liczy najgłośniejszy możliwy wynik czynności (przy zamku porażkę).

**Drzwi i wrogowie.** Walczący i nasłuchujący wróg otwiera na swojej drodze drzwi bez zamka i zostawia je otwarte. Kosztuje to jedno pole ruchu więcej i robi hałas 2. Zamkniętych na zamek nie otwiera.

## 4. Ogień

- Palne są: oliwa, pajęczyna, skrzynie, beczka i drzwi. Podpala je ognisty pocisk, bohater obok (z pochodnią albo jako Ilsa), płonący sąsiad i skutek `ignite`. Ognistym pociskiem można celować w rzecz: trafia zawsze, zapala też znicz i robi hałas strzału.
- Płonie się: pajęczyna 1 chwilę, oliwa 2, skrzynie i drzwi 3. Potem rzecz znika. Beczka wybucha: znika i zapala od razu wszystkie sąsiednie pola na 1 chwilę, a palne rzeczy na nich na ich własny czas. Rogów wybuch nie ścina, tak jak ruch.
- Co chwilę ogień przechodzi na palne rzeczy stojące obok w linii prostej (nie na skos). Najpierw rozchodzi się ogień istniejący, potem ubywa mu czasu; świeżemu dopiero w następnej chwili, więc obejmie cały łańcuch.
- Kto wejdzie na płonące pole albo zacznie na nim turę, dostaje 1k6 od ognia. Nikt nie wchodzi w ogień z własnej woli; wpycha się tam innych. Kto już stoi w ogniu, może z niego wyjść. Kto nie ma własnej tury (poza walką każdy, w walce śpiący, nasłuchujący i postronny), płonie co chwilę, zanim ubędzie jej ogniowi.
- Płonącej rzeczy nie da się użyć, a pola pod własnymi nogami podpalić ani pochodnią, ani pociskiem.

**Chwila** to runda walki, a poza walką każda czynność oraz każde 6 kroków. Kroki liczy się osobno dla każdego bohatera i sumuje między ruchami, więc krótki ruch nie jest ani czynnością, ani darmowy. Rozmowa, podróż (także na inne wejście tego samego miejsca) i czynność, która zaczęła walkę, nie zużywają chwili. Gdy w jej trakcie zacznie się rozmowa albo podróż, reszta chwili przepada. Nie mija też, gdy nikt z drużyny już nie stoi.

## 5. Eksploracja

- Bez inicjatywy i limitu ruchu. Droga prowadzi tylko przez poznane pola.
- `march`: bohater prowadzi, a po każdym jego kroku reszta dochodzi za nim gęsiego i staje najbliżej, nie wyprzedzając go. Hałas robi (jeden na krok) i chwilę odmierza tylko prowadzący. Nikt nie kończy na zajętym polu, a wąski korytarz nie rozdziela drużyny. Nowy wróg, rozmowa i początek walki zatrzymują wszystkich. Leżący i nieobecny nie idzie. `move`: idzie jeden, ciszej.
- Kamyk leci do 8 pól, na poznane pole w linii wzroku. Rzucają tylko bohaterowie.
- Rzeczy używa się z sąsiedniego pola, a używają ich tylko bohaterowie. Drzwi i schody bez zamka nie wymagają próby.
- Pola skrzyń, beczki, zamkniętych drzwi, skrzyni, grobowca, ołtarza i znicza są zajęte: nie da się tam wejść.

| Rzecz | Czasowniki |
|---|---|
| drzwi, skrzynia | otwórz, zamknij; z zamkiem: otwórz zamek (zwinność ≥ `lock`; koszt i porażka: hałas 4), wyważ (krzepa ≥ `lock`; zawsze hałas 8; koszt: 1k4 obrażeń); udana próba od razu otwiera |
| grobowiec | odsuń (krzepa ≥ `lock`, bez progu od razu; zawsze hałas 5) |
| skrzynie, beczka | przepchnij o pole od siebie, jeśli jest wolne (hałas 5); oliwa i pajęczyna nie przeszkadzają, inne rzeczy tak |
| znicz | zapal (z pochodnią albo jako Ilsa), zgaś |
| każda palna rzecz | podpal (z pochodnią albo jako Ilsa) |
| dźwignia, ołtarz, inskrypcja | pociągnij, przeszukaj, przeczytaj |
| schody | przejdź: cała drużyna zmienia miejsce, gdziekolwiek stoi reszta; w bezpiecznym miejscu z każdego pola |

- Próba zamka i wyważania z porażką nie blokuje rzeczy, ale hałas zostaje. Udane użycie, także bez próby, uruchamia sceny `use`, a porażka nie. Przy schodach scena rusza przed odejściem; gdy zacznie rozmowę albo walkę, drużyna zostaje i schodów trzeba użyć jeszcze raz.
- Gdy skrzynie blokuje coś albo ktoś, o kim drużyna nie wie, odmowy nie ma: robią hałas i stoją dalej. Tak samo drzwi, które nie dają się domknąć: hałas 2.
- Po każdej chwili, także w walce, nasłuchujący idą do 3 pól ruchu w stronę hałasu. Kto po drodze zauważy drużynę, staje i walczy od swojej tury.
- Atak albo czar na wroga, który nie walczy, to **zasadzka**: rozstrzyga się od razu, a dopiero potem zaczyna się walka. Bohater, który zaatakował, nie ma akcji w pierwszej turze.

**Mapa zejścia** pokazuje miejsca, w których drużyna była, i te, do których widziała schody. Głębokość liczy się po schodach, które zna. O wrogu mówi to, co robił, gdy widziano go ostatnio; po odejściu drużyny walczący i nasłuchujący liczą się jako czuwający. Miejsce jest bez powrotu, gdy żadne schody, także przez inne miejsca, nie prowadzą stamtąd tutaj.

## 6. Walka

**Początek.** Gdy pierwszy wróg zacznie walczyć: k20 + czujność dla przytomnych bohaterów i walczących wrogów, od najwyższej; przy remisie pierwszeństwo ma istota dodana wcześniej (bohaterowie są na początku listy). Kto dołącza w trakcie, rzuca wtedy i wchodzi na swoje miejsce, ale nie odbiera trwającej tury. Początek walki to hałas 8 na polu pierwszego walczącego wroga. Kolejka otwiera się po scenach początku walki.

**Tura.** Ruch równy szybkości, jedna akcja, reakcja odnawiana na początku tury. Gruz kosztuje 2, pole towarzysza też 2 i nie można na nim stanąć; tak samo pole leżącego, postronnego i poddanego. Kto pada albo musi się zatrzymać na cudzym polu, wraca na ostatnie wolne i odzyskuje ruch. Rogów nie ścina się przy ścianach, skrzyniach, beczkach ani zamkniętych drzwiach. Przez pole wroga się nie przechodzi.

**Okoliczności ciosu**

| | |
|---|---|
| +4 | cel się nie spodziewa (śpi, czuwa, nasłuchuje) |
| +4 | ktoś pomógł (`help`), jednorazowo |
| +2 | osaczony: przy celu stoi inny przytomny towarzysz atakującego; tylko wręcz |
| +2 | cel rozpoznany (Czytanie kości) |
| -4 | ciemno: cel nie stoi w świetle i jest dalej niż 1 pole |
| -4 | strzał, gdy walczący przeciwnik stoi tuż obok strzelca |
| -4 | strzał dalej niż `range` |
| -2 | osłona: na linii strzału stoją skrzynie albo beczka |
| -2 | za tarczą: cel stoi obok walczącego kapitana |

Podpowiedź liczona z pola, na które bohater dopiero dojdzie, nie uwzględnia kapitana, którego odsłoni po drodze jego własna pochodnia. Liczą się tylko istoty, które zna strona atakującego: niewidziany kapitan nie osłania, a podpowiedź go nie zdradza. Poddanych, postronnych i leżących się nie atakuje.

**Obrażenia.** Trafienie krytyczne podwaja kości. Wrażliwość podwaja wynik. **Cios Miry** (każdego łotrzyka): raz na turę +2k6, gdy cel jest osaczony albo się nie spodziewa.

**Czynności.** Atak, Roztrzaskanie, sprint (ruch + szybkość), pomoc, odpychanie, rzecz, kamyk, czynność z talentu. Bez akcji: ruch, drzwi bez zamka, pochodnia, schody, koniec tury.

- **Pomoc:** leżący sąsiad wstaje z 1 PW i raną; ruszy się dopiero w swojej następnej turze. Stojący sąsiad ma +4 do następnego rzutu.
- **Odpychanie:** krzepa przeciw progowi 10 + wyższa z krzepy i zwinności celu. Sukces przesuwa sąsiedniego przeciwnika o pole od siebie. Gdy pole jest zajęte, to ściana albo droga ścinałaby róg, cel zostaje i traci reakcję. Z okoliczności działa tu tylko pomoc. Próba podrywa cel do walki. Odepchnięcie nie prowokuje ataków, ale wpycha w ogień.
- **Okazyjny atak:** reakcja walczącego wręcz, gdy przeciwnik wychodzi z jego zasięgu. Każdy ma jedną reakcję, więc droga z kilkoma wyjściami z zasięgu tego samego wroga prowokuje raz.
- **Roztrzaskanie:** 3k8 w promieniu 2 (kwadrat odległości ≤ 4) w linii wzroku środka; krzepa ≥ 13 zmniejsza o połowę (to zwykły rzut, więc naturalna 1 i 20 działają). Celuje się w poznane pole, ale nie w same zamknięte drzwi: rozbija się je, celując obok, a czar nie przechodzi przy tym na drugą stronę. Rani też swoich, rozbija skrzynie, beczki, znicze i drzwi. Jeden rzut obrażeń na czar, potem obrony w kolejności listy istot.
- **Każdy cios, także chybiony, i każdy zraniony wróg** podrywa cel do walki.

**Zapowiedzi.** Szkielet mag, który widzi co najmniej dwóch bohaterów w kwadracie 3×3 i ostatnio nie zapowiadał, zamiast ataku zapowiada „Zimny krąg” na te 9 pól. Środek ma w linii wzroku, do 12 pól, a po zapowiedzi ma turę przerwy. Na początku jego następnej tury każdy w kręgu, także szkielet, dostaje 3k6 (krzepa ≥ 12 to połowa). Dowolne obrażenia albo odepchnięcie maga przerywają zapowiedź. Gracz widzi pola od razu.

**Powalenie.** Bohater z 0 PW leży. Wrogowie go nie atakują. Inna istota z 0 PW ginie. Po walce leżący wstają z 1 PW i raną. Rana to -3 do maksimum PW aż do noclegu.

**Koniec walki.** Gdy nikt już nie walczy. Znikają pomoc, rozpoznanie i zapowiedzi, leżący wstają, a nasłuchujący dalej szukają.

**Zgubiony trop.** Walczący dzielą się wiedzą, więc gubią drużynę razem. Gdy przez dwie pełne rundy żaden nie zobaczy nikogo z niej, przestają walczyć, nasłuchują tam, gdzie widzieli ją ostatnio, a potem wracają na posterunki. To koniec walki bez zwycięstwa: `Zgubili wasz trop.`, bez momentu `battle_won`.

**Odwrót.** W walce bohater obok schodów może wyjść; nie prowokuje to ataków. Leżący towarzysze obok niego wychodzą razem z nim. Ostatni przytomny na mapie nie wyjdzie, dopóki ktoś inny na niej leży: „Bran leży. Nikogo nie zostawicie.” Kto wyszedł, czeka za progiem i nie ma go na mapie. Gdy wyjdą wszyscy, idą razem tam, dokąd prowadzą schody ostatniego; miejsce zapamiętuje swój stan, a wrogowie wracają na posterunki. Gdy walka skończy się wcześniej, czekający wracają na pola obok schodów, a gdy te są zajęte albo odcięte, na najbliższe wolne. Gdy na mapie nie stoi już nikt, jest klęska całej drużyny, także tych zza progu.

**Klęska.** Gdy nie ma przytomnego bohatera (inne istoty się nie liczą), uruchamiają się sceny `party_down`. Potem, jeśli scena sama nie przeniosła drużyny, budzi się ona w ostatnim bezpiecznym miejscu: każdy ma 1 PW i nową ranę, przepada jedna świeca, wrogowie tamtego miejsca wracają na posterunki. Bez bezpiecznego miejsca scenariusz kończy się zakończeniem `defeat`.

## 7. Zapasy i odpoczynek

- **Krótki postój** (poza walką, gdy nikt nie nasłuchuje): spala świecę, leczy połowę maksimum PW w górę i oddaje Ilsie komórkę.
- **Nocleg** (bezpieczne miejsce): pełne PW, komórki i świece do stanu początkowego, rany znikają. Potem sceny `rested`; to one przesuwają zegar.
- Na poziomie „Próba” nocleg leczy jedną ranę. Na poziomie „Opowieść” drużyna zaczyna z dwiema iskrami więcej.

## 8. Rozwój

Skutek `milestone` podnosi poziom drużyny (najwyżej 2). W bezpiecznym miejscu każdy bohater wybiera talent progu i może go tam zmienić za darmo. Treść reguł: `core/talents.blood`. Doświadczenie nie zależy od liczby zabitych.

## 9. Opowieść

Schemat danych: `core/content.blood`.

- **Kiedy gra szuka scen.** Przy każdej chwili z `Moment` sprawdza sceny w kolejności z pliku. Scena rusza, gdy zgadza się moment, wszystkie `if` i żaden `unless`. Skutki `do` wykonują się od razu, a rozmowa (`nodes`) czeka, aż skończy się trwająca. Scena bez `again` rusza raz i jest oznaczana jako odegrana, zanim wykonają się jej skutki.
- **`talk` i `use`** wybierają tylko pierwszą pasującą scenę. `topic` jest napisem na przycisku.
- **Rozmowa** wstrzymuje turę i świat. Momenty, które nadejdą w jej trakcie, czekają w kolejce na jej koniec. Węzeł bez odpowiedzi czeka na `choose` z numerem 0, czyli „Dalej”, i przechodzi do `next` albo się kończy.
- **Odpowiedzi** z niespełnionym warunkiem i polem `locked` widać z powodem, bez niego są ukryte. Numer odpowiedzi to miejsce na liście w pliku.
- **Kto odpowiada:** bohater z `who`, wskazany w komendzie albo ten z najlepszą szansą.
- **`stakes`** zapisują wspomnienia od razu po wyborze, bez względu na wynik próby.
- **Kolejność skutków odpowiedzi:** wspomnienia, próba, kwestie, `do`, przejście do `next`.
- **Kolejność po czynności.** Gra robi po jednej rzeczy i za każdym razem zaczyna od początku listy:
  1. opowieść się skończyła: nic więcej się nie dzieje, a czekające momenty przepadają;
  2. trwa rozmowa: sprawdzają się tylko cele, a ich momenty idą na koniec kolejki;
  3. nikt z drużyny nie stoi: klęska;
  4. ktoś czeka w kolejce: odgrywa się jeden, najstarszy moment;
  5. cele;
  6. początek albo koniec walki, dołączający, następna tura.
- **Odłożony moment pamięta miejsce,** w którym nadszedł. `enter`, `zone`, `talk`, `use`, `battle_started`, `battle_won` i `round` przepadają, gdy drużyna jest już gdzie indziej. `start`, `down`, `rested`, `goal_done`, `clock` i `party_down` odgrywają się zawsze.
- **Rzeczy i podróż w skutkach.** `light`, `open` i `reveal` dotyczą bieżącego miejsca. `open` zdejmuje zamek na dobre, a drzwi, w których ktoś stoi, nie zamknie. `travel` kończy walkę bez zwycięstwa: leżący wstają z raną, wrogowie z opuszczonego miejsca wracają na posterunki, a poza tym zostaje ono takie, jakie było.
- **Cele** sprawdzają się po każdej komendzie i na początku rundy, w pętli, aż nic się nie zmieni: spełniony cel może dodać następny. Bez `endings` scenariusz wygrywa się zakończeniem `victory`, gdy wszystkie cele są spełnione.

## 10. Mistrz gry

`direct` wykonuje skutki po kolei; błąd w jednym cofa wszystkie.

- Wolno: `say` (do 400 znaków), `spawn`, `stand_down`, `rouse`, `add_goal`, `finish_goal`, `drop_goal`, `set`, `add`, `tick`, `supply` (świece i iskry od -1 do 2), `light`, `open`, `reveal`, `noise`, `play`.
- Nie wolno: `finish`, `travel`, `hurt`, `ignite`, `remove`, `remember`, `milestone`, `join`, `leave`. Mistrz gry nie rozstrzyga za gracza.
- `spawn` kosztuje `threat` z budżetu, wymaga wolnego pola poza wzrokiem drużyny, z którego da się do niej dojść, i identyfikatora, którego nie używa ani żadna istota, ani scenariusz.
- Ostatniego niespełnionego celu nie można usunąć.

## 11. Boty

- Deterministyczne: ten sam stan daje tę samą czynność. Nie znają niczego, czego nie widzi ich strona.
- Wróg wybiera z ruchów i ciosów ten o najlepszym wyniku: szansa × obrażenia (z wrażliwością, nie więcej niż PW celu), premia za powalenie, kara za okazyjne ataki i drogę, dla strzelców premia za dystans, dla walczących wręcz za osaczenie. Omija ogień i światło go nie dziwi.
- Na poziomie „Opowieść” wybiera drugi najlepszy cios, jeśli jest. Na poziomie „Próba” ceni osaczenie cztery razy bardziej i skupia ataki na najciężej rannym.
- Bot drużyny gra cały scenariusz: walczy, zwiedza, używa rzeczy, rozmawia (losuje odpowiedzi z ziarna), odpoczywa, gdy PW spadną poniżej połowy, i wybiera talenty.

## 12. Kontrakty, których łatwo nie dotrzymać

1. Ten sam scenariusz, `Setup` i lista komend dają identyczny skrót stanu natywnie i w WASM.
2. Odrzucona komenda nie zmienia niczego, nawet generatora liczb losowych.
3. Kolejność rzutów jest częścią zasad: k20 (przy iskrze dwa), potem obrażenia tylko po trafieniu; inicjatywa w kolejności listy istot.
4. `seen` w zdarzeniu mówi, czy drużyna je widziała. Klient, dziennik gracza i agent drużyny nie dostają reszty.
5. Każdy krok marszu po kolei: kolizja, okazyjne ataki, przesunięcie, ogień, światło i wzrok, strefy, przerwanie. Wróg przed kolizją otwiera drzwi.
6. Przybysz z wyższą inicjatywą nie odbiera nikomu trwającej tury.
7. Dwa skutki z jednej komendy mogą zależeć od siebie: `[spawn b, add_goal „pokonaj b”]` jest poprawne.

## 13. Granice scenariusza

Sprawdza je `review`, zanim ktokolwiek zbuduje świat: poza nimi rdzeń zjada całą pamięć albo się przepełnia.

- Mapa od 8 do 32 pól w każdą stronę; od 1 do 12 miejsc i od 1 do 4 bohaterów.
- W miejscu najwyżej 16 istot i 64 rzeczy, licząc te ze znaków mapy. Scen najwyżej 200.
- `candles` 0-20, `sparks` 0-3, `director_budget` 0-50, `lock` i `hidden` 0-30, rozmiar zegara 2-12.
- Wejścia, rzeczy, istoty i całe strefy leżą na mapie. Pola w skutkach `spawn`, `ignite` i `noise` (także w rozmowach) mają numery od 0 do 31.
