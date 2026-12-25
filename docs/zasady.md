# Zasady

Specyfikacja rdzenia (`core/`). Gdy kod i ten dokument się różnią, popraw jedno z nich w tym samym PR-ze.
Odległości są w polach, a skos liczy się jak jedno pole. Reguły działają tak samo na drużynę i na wrogów, chyba że napisano inaczej.
Drużyna to tylko bohaterowie scenariusza. Istota z listy miejsca albo ze skutku `spawn` nie może mieć strony `party`; kto pomaga drużynie bez gracza, jest postronny (`others`).

## 1. Rozstrzyganie

`k20 + premia + okoliczności ≥ próg`. Naturalna 1 zawsze przegrywa, naturalna 20 zawsze wygrywa. Kod: `core/check.blood`.

- **Okoliczności** to liczby z nazwą: ±2 zwykła, ±4 mocna. Sumują się. Ta sama lista zasila rzut i podpowiedź przed rzutem.
- **Sukces z kosztem:** zabrakło najwyżej 5 i sytuacja przewiduje cenę (rozmowa z polem `cost`, zamek, wyważanie). Ciosy nie mają kosztu.
- **Iskra:** dwa rzuty, liczy się lepszy. Wydaje się ją przed rzutem, a przy czynności bez rzutu jest odmowa `Tu nie ma rzutu.`, bez względu na to, ile iskier zostało. Drużyna ma najwyżej 3. Porażka w próbie poza walką daje iskrę.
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

- Wzrok blokują ściany, zamknięte drzwi i nieodkryte rzeczy, które zajmują pole. Skrzynie, beczki i ogień go nie blokują.
- Źródła światła: pochodnia bohatera 5, znicz 5, ogień 4, wszystkie w linii wzroku. Pochodnia leżącego pali się dalej. W miejscu bez `dark` jasno jest wszędzie.
- Pole **widać**, gdy bohater ma je w linii wzroku i jest oświetlone albo leży najwyżej 2 pola od niego. Pole raz widziane zostaje zapamiętane.
- Istotę widać na tych samych warunkach. Drużyna zna tylko istoty, które widzi. Walczący wrogowie widzą bohaterów tak samo i dzielą się tą wiedzą; gdy wszyscy stracą drużynę z oczu, idą tam, gdzie ją ostatnio widzieli, a potem na posterunek.
- O niewidzianej istocie i nieznanej rzeczy odmowa mówi to samo, co o nieistniejącej.
- Niewidziana istota nie ma imienia. Strzał z ciemności widać jako „Ktoś z ciemności”, a zapowiedziane pola bez sprawcy.
- **Czuwający** i **nasłuchujący** wróg zauważa bohatera w linii wzroku do 12 pól, jeśli bohater stoi w świetle, a do 2 pól zawsze. **Śpiący** nie widzi nic.
- Kto zauważy drużynę, podnosi alarm: wrogowie do 5 pól w jego linii wzroku też ruszają do walki, śpiący również. Alarm przechodzi dalej łańcuchem. Podnosi go w tej jednej chwili każdy, kto zaczyna walczyć: zauważył, oberwał albo został poderwany przez scenę.
- Zauważenie przez drużynę nowej wrogiej istoty przerywa ruch na pierwszym polu, na którym można stanąć. Nowa to także ta, która wyszła zza rogu ponownie. Tak samo przerywa ruch początek walki, a rozmowa zatrzymuje go od razu, choćby na cudzym polu. Niewykorzystany ruch zostaje.
- Rzeczy z `hidden` odsłaniają się same, gdy przytomny bohater widzi ich pole (w świetle albo do 2 pól), najdalej z 5 pól, i `10 + czujność ≥ hidden`. Ukryte drzwi, które ktoś otworzył, odkrywa każdy, kto zobaczy przejście.
- Nieodkryta rzecz, która zajmuje pole, jest ścianą we wszystkim: na mapie, w opisie i na planszy, w drodze i na rogu, dla wzroku, światła, hałasu, strzału, czaru, Zimnego kręgu, kamyka i talentów, w ostrzeżeniach i odmowach. Dla wrogów też, więc ich zachowanie jej nie zdradza; tylko drzwi bez zamka otwierają sobie po drodze także wtedy, gdy drużyna o nich nie wie. Roztrzaskanie jej nie rozbija, a ogień nie zapala ani jej, ani jej pola. Kto ją odkryje, od razu widzi, co stało za nią, o ile ona sama nie zasłania. Mistrz gry widzi prawdę.

## 3. Hałas

Hałas ma miejsce i siłę, a siła 0 to cisza. Wróg słyszy go, gdy `odległość + 3 (jeśli dzieli ich ściana albo zamknięte drzwi) ≤ siła`.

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

- Palne są: oliwa, pajęczyna, skrzynie, beczka i odkryte drzwi. Podpala je ognisty pocisk, bohater obok (z pochodnią albo jako Ilsa), płonący sąsiad i skutek `ignite`. Ognistym pociskiem można celować w rzecz: trafia zawsze, zapala też znicz i robi hałas strzału.
- Płonie się: pajęczyna 1 chwilę, oliwa 2, skrzynie i drzwi 3. Potem rzecz znika. Beczka wybucha: znika i zapala od razu wszystkie sąsiednie pola na 1 chwilę, a palne rzeczy na nich na ich własny czas. Rogów wybuch nie ścina, tak jak ruch.
- Co chwilę ogień przechodzi na palne rzeczy stojące obok w linii prostej (nie na skos). Najpierw rozchodzi się ogień istniejący, potem ubywa mu czasu; świeżemu dopiero w następnej chwili, więc obejmie cały łańcuch.
- Kto wejdzie na płonące pole albo zacznie na nim turę, dostaje 1k6 od ognia. Nikt nie wchodzi w ogień z własnej woli; wpycha się tam innych. Kto już stoi w ogniu, może z niego wyjść. Ogień, którego drużyna nie widzi, nie zmienia ani listy pól, ani drogi: kto w niego wejdzie, płonie. Kto nie ma własnej tury (poza walką każdy, w walce śpiący, nasłuchujący i postronny), płonie co chwilę, zanim ubędzie jej ogniowi.
- Płonącej rzeczy nie da się użyć, a pola pod własnymi nogami podpalić ani pochodnią, ani pociskiem.

**Chwila** to runda walki, a poza walką każda czynność oraz każde 6 kroków. Kroki liczy się osobno dla każdego bohatera i sumuje między ruchami, więc krótki ruch nie jest ani czynnością, ani darmowy. Rozmowa, podróż (także na inne wejście tego samego miejsca) i czynność, która zaczęła walkę, nie zużywają chwili. Gdy w jej trakcie zacznie się rozmowa, podróż albo klęska, reszta chwili przepada. Nie zaczyna się też, gdy nikt z drużyny już nie stoi.

## 5. Eksploracja

- Bez inicjatywy i limitu ruchu. Droga prowadzi tylko przez poznane pola, a rogu, którego drużyna nie zna, się nie ścina.
- `march`: bohater prowadzi, a po każdym jego kroku reszta dochodzi za nim gęsiego i staje najbliżej, nie wyprzedzając go. Hałas robi (jeden na krok) i chwilę odmierza tylko prowadzący. Nikt nie kończy na zajętym polu, a wąski korytarz nie rozdziela drużyny. Nowy wróg, rozmowa i początek walki zatrzymują wszystkich. Leżący i nieobecny nie idzie. `move`: idzie jeden, ciszej.
- Kamyk leci do 8 pól, na poznane pole w linii wzroku. Rzucają tylko bohaterowie.
- Rzeczy używa się z sąsiedniego pola, a używają ich tylko bohaterowie. Drzwi i schody bez zamka nie wymagają próby.
- Pola skrzyń, beczki, zamkniętych drzwi, skrzyni, grobowca, ołtarza i znicza są zajęte: nie da się tam wejść.

| Rzecz | Czasowniki |
|---|---|
| drzwi, skrzynia | otwórz, zamknij; z zamkiem: otwórz zamek (zwinność ≥ `lock`; koszt i porażka: hałas 4), wyważ (krzepa ≥ `lock`; zawsze hałas 8, a po nim koszt: 1k4 obrażeń); udana próba od razu otwiera |
| grobowiec | odsuń (krzepa ≥ `lock`, bez progu od razu; zawsze hałas 5) |
| skrzynie, beczka | przepchnij o pole od siebie, jeśli jest wolne (hałas 5); oliwa i pajęczyna nie przeszkadzają, inne rzeczy tak |
| znicz | zapal (z pochodnią albo jako Ilsa), zgaś |
| każda palna rzecz | podpal (z pochodnią albo jako Ilsa) |
| dźwignia, ołtarz, inskrypcja | pociągnij, przeszukaj, przeczytaj |
| schody | przejdź: cała drużyna zmienia miejsce, gdziekolwiek stoi reszta; w bezpiecznym miejscu z każdego pola |

- Próba zamka i wyważania z porażką nie blokuje rzeczy, ale hałas zostaje. Udane użycie, także bez próby, uruchamia sceny `use`, a porażka nie. Przy schodach scena rusza przed odejściem; gdy zacznie rozmowę, zacznie walkę albo ją zakończy, drużyna zostaje i schodów trzeba użyć jeszcze raz.
- Gdy skrzynie blokuje coś albo ktoś, o kim drużyna nie wie, odmowy nie ma: robią hałas i stoją dalej. Tak samo drzwi, które nie dają się domknąć: hałas 2.
- Po każdej chwili, także w walce, nasłuchujący idą do 3 pól ruchu w stronę hałasu. Kto po drodze zauważy drużynę, staje i walczy od swojej tury.
- Atak albo czar na wroga, który nie walczy, to **zasadzka**: rozstrzyga się od razu, a dopiero potem zaczyna się walka. Bohater, który zaatakował, nie ma akcji w pierwszej turze.

**Mapa zejścia** pokazuje miejsca, w których drużyna była, i te, do których widziała schody. Głębokość liczy się po schodach, które zna. O wrogu mówi to, co robił, gdy widziano go ostatnio; po odejściu drużyny walczący i nasłuchujący liczą się jako czuwający. Miejsce jest bez powrotu, gdy żadne schody, także przez inne miejsca, nie prowadzą stamtąd tutaj.

## 6. Walka

**Początek.** Gdy pierwszy wróg zacznie walczyć: k20 + czujność dla przytomnych bohaterów i walczących wrogów, od najwyższej; przy remisie pierwszeństwo ma istota dodana wcześniej (bohaterowie są na początku listy). Kto dołącza w trakcie, rzuca wtedy i wchodzi na swoje miejsce, ale nie odbiera trwającej tury. Początek walki to hałas 8 na polu pierwszego walczącego wroga. Kolejka otwiera się po scenach początku walki.

**Tura.** Ruch równy szybkości, jedna akcja, reakcja odnawiana na początku tury. Gruz kosztuje 2, pole towarzysza też 2 i nie można na nim stanąć; tak samo pole leżącego, postronnego i poddanego. Kto pada albo musi się zatrzymać na cudzym polu, wraca na ostatnie wolne i odzyskuje ruch razem z przebytymi polami, ale nie tymi, które odmierzyły już chwilę. Rogów nie ścina się przy ścianach, skrzyniach, beczkach ani zamkniętych drzwiach. Przez pole wroga się nie przechodzi.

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
- **Roztrzaskanie:** 3k8 w promieniu 2 (kwadrat odległości ≤ 4) w linii wzroku środka; krzepa ≥ 13 zmniejsza o połowę (to zwykły rzut, więc naturalna 1 i 20 działają). Celuje się w poznane pole, ale nie w same zamknięte drzwi: rozbija się je, celując obok, a czar nie przechodzi przy tym na drugą stronę. Rani też swoich, rozbija odkryte skrzynie, beczki, znicze i drzwi. Jeden rzut obrażeń na czar, potem obrony w kolejności listy istot.
- **Każdy cios, także chybiony, i każdy zraniony wróg** podrywa cel do walki.

**Zapowiedzi.** Szkielet mag, który widzi co najmniej dwóch bohaterów w kwadracie 3×3 i ostatnio nie zapowiadał, zamiast ataku zapowiada „Zimny krąg” na te pola, bez ścian. Środek ma w linii wzroku, do 12 pól, a po zapowiedzi ma turę przerwy. Na początku jego następnej tury każdy w kręgu, także szkielet, dostaje 3k6 (krzepa ≥ 12 to połowa). Dowolne obrażenia albo odepchnięcie maga przerywają zapowiedź. Gracz widzi pola od razu.

**Powalenie.** Bohater z 0 PW leży. Wrogowie go nie atakują. Inna istota z 0 PW ginie. Po walce leżący wstają z 1 PW i raną. Rana to -3 do maksimum PW aż do noclegu.

**Koniec walki.** Gdy nikt już nie walczy. Znikają pomoc, rozpoznanie i zapowiedzi, leżący wstają, a nasłuchujący dalej szukają.

**Zgubiony trop.** Walczący dzielą się wiedzą, więc gubią drużynę razem. Gdy przez dwie pełne rundy żaden nie zobaczy nikogo z niej, przestają walczyć, nasłuchują tam, gdzie widzieli ją ostatnio, a potem wracają na posterunki. To koniec walki bez zwycięstwa: `Zgubili wasz trop.`, bez momentu `battle_won`.

**Odwrót.** W walce bohater obok schodów może wyjść; nie prowokuje to ataków. Leżący towarzysze obok niego wychodzą razem z nim. Ostatni przytomny na mapie nie wyjdzie, dopóki ktoś inny na niej leży: „Bran leży. Nikogo nie zostawicie.” Kto wyszedł, czeka za progiem i nie ma go na mapie. Gdy wyjdą wszyscy, idą razem tam, dokąd prowadzą schody ostatniego; miejsce zapamiętuje swój stan, a wrogowie wracają na posterunki. Gdy walka skończy się wcześniej, czekający wracają na pola obok schodów, a gdy te są zajęte albo odcięte, na najbliższe wolne. Gdy na mapie nie stoi już nikt, jest klęska całej drużyny, także tych zza progu.

**Klęska.** Gdy nie ma przytomnego bohatera (inne istoty się nie liczą), uruchamiają się sceny `party_down`. Jeśli żadna nie przeniosła drużyny ani nie skończyła opowieści, drużyna od razu budzi się przy wejściu do ostatniego bezpiecznego miejsca, także gdy właśnie w nim padła: każdy ma 1 PW i nową ranę, przepada jedna świeca, a wrogowie opuszczonego miejsca wracają na posterunki. Skutki sceny dzieją się od razu, a jej rozmowa zaczyna się dopiero po przebudzeniu i widzi już nowe miejsce. Bez bezpiecznego miejsca opowieść kończy się zakończeniem `defeat`, a rozmowy nie ma. Tak samo kończy się, gdy sceny powalają drużynę po każdym przebudzeniu.

## 7. Zapasy i odpoczynek

- **Krótki postój** (poza walką i poza bezpiecznym miejscem): spala świecę, leczy połowę maksimum PW w górę i oddaje Ilsie komórkę.
- **Nocleg** (tylko w bezpiecznym miejscu): pełne PW, komórki i świece do stanu początkowego, rany znikają. Świec znalezionych ponad ten stan nie zabiera. Potem sceny `rested`; to one przesuwają zegar.
- Powody odmowy: `Ktoś was szuka.` (w miejscu ktoś nasłuchuje; dotyczy też noclegu) i `Brak świec.` Pierwszy z nich to jedyna wiadomość o kimś, kogo drużyna nie widzi, i jest świadoma: słychać, że ktoś chodzi. Nie mówi, kto ani gdzie.
- **Cena jest znana przed odpoczynkiem:** `spala świecę` albo `Rany znikną. Mur pęka: 2 z 3.` Liczy ją cała noc przespana na kopii stanu: wymienia zegary, które przesuną sceny `rested` pasujące w tej chwili i to, co z nich wyniknie, czyli cele, następne sceny i klęska. Zmian z odpowiedzi w rozmowie po noclegu nie zapowiada.
- Na poziomie „Próba” nocleg leczy jedną ranę, a cena mówi `Zniknie jedna rana.` Na poziomie „Opowieść” drużyna zaczyna z dwiema iskrami więcej.

## 8. Rozwój

Skutek `milestone` podnosi poziom drużyny (najwyżej 2). W bezpiecznym miejscu, poza walką, każdy bohater wybiera po jednym talencie z każdego odblokowanego progu i może go tam podmienić za darmo na drugi z tej samej pary; wybrany już ma powód `Już wybrany.` Zdanie talentu w `core/talents.blood` jest obietnicą dla gracza. Doświadczenie nie zależy od liczby zabitych.

**Kto i co może**

| Talent | Doprecyzowanie |
|---|---|
| Zasłona | Działa sama. Gdy cios albo strzał pojedynczego wroga mierzy w towarzysza, obok którego stoi przytomny bohater (nie za rogiem, którego nie ściąłby krok: rozdz. 6) z Zasłoną i wolną reakcją, trafia w niego, a rachunek (KP, okoliczności) liczy się już dla zasłaniającego. Nie dotyczy czarów, kręgów, ognia ani okazyjnych ataków. Z dwóch zasłaniających pierwszy na liście. |
| Szarża | Liczą się pola przebyte w tej turze przed ciosem. Odepchnięcie działa jak udane odpychanie: te same przeszkody, ogień, linki i strefy, a zablokowany cel zostaje i traci reakcję. Nie działa poza walką, w rozkazie ani w okazyjnym ataku. |
| Nie przejdą | Trafiony zostaje na polu, z którego wychodził, i kończy ruch (niżej). |
| Rozkaz | Akcja Brana i reakcja towarzysza, bez iskry. Towarzysz bije ze swojego pola wroga i bronią, które dają najwyższy wynik szansa × obrażenia (nie więcej niż PW celu), przy remisie pierwsze. `Legal` ma wpis `Rozkaz: Mira` na każdego przytomnego towarzysza na mapie, z rachunkiem i ostrzeżeniem `Cel: Szkielet.`; bez celu powód `Nikogo nie sięga.` |
| Kształt czaru | Roztrzaskanie omija bohaterów, także rzucającą, ale nie postronnych ani rzeczy. `Game.blast` nie podaje ich pól. |
| Zimny płomień | `Zapal`, `Podpal` i `Zgaś` z odległości do 12 pól w linii wzroku; w walce kosztuje akcję. `Zgaś` działa też na każdą rzecz, na której polu widać ogień: gasi pole, a rzecz zostaje. |
| Echo | Kto walczy, nie obronił się przed Roztrzaskaniem i przeżył, traci reakcję do początku swojej następnej tury i ma w niej ruch 0, a sprint go nie przywraca. Atakować może. Z zasadzki trwa do pierwszej tury. Postronnego, który nie ma tur, nie dotyczy. |
| Czytanie kości | Akcja i próba: wiedza ≥ 10 + czujność wroga, do 12 pól w linii wzroku, z pomocą i iskrą; porażka zabiera akcję. Sukces rozpoznaje do końca walki. |
| Z cienia | „Nie widzi cię”: cel się nie spodziewa albo jego strona nie zna teraz pola, z którego pada cios. Każde trafienie jest wtedy krytyczne. |
| Lekkie stopy | Własne kroki mają siłę 0, także po gruzie, i nie prowokują. W marszu hałasuje reszta drużyny. `Game.step_noise` i `MoveOption.provokes` mówią to samo. |
| Znikam | Po ataku w swojej turze +3 pola ruchu, także po pudle, o ile został jeszcze walczący wróg. |
| Linka | Akcja (można też poza walką): na wolnym sąsiednim polu bez ognia; pola podaje `Game.snares`. Drużyna ma w miejscu najwyżej jedną, nowa zdejmuje starą. Wróg jej nie widzi. Pierwszy, który na nią wejdzie, także odepchnięty i nasłuchujący, kończy ruch, a linka znika. Ogień ją przepala. |

**Koniec ruchu** (Nie przejdą, Linka): ruch spada do 0 i w tej turze nie wraca nawet po sprincie; resztę tury można zagrać.

**Odepchnięty na linkę** (Odepchnij i Szarża) nie idzie we własnej turze, więc linka zabiera mu ruch z następnej: ma w niej 0, a sprint go nie przywraca. Reakcję zachowuje.

**Zamiar** rozpoznanego wroga to jego następna tura rozegrana przez bota na kopii stanu, aż do pierwszego ciosu, zapowiedzi albo końca: `uderzy: Mira`, `strzeli: Mira`, `zapowie: Zimny krąg`, `podejdzie: Bran` (zrobi krok i nie uderzy), `szuka was` (zrobi krok, nie znając drużyny; nasłuchujący także wtedy, gdy tylko otworzy drzwi i zacznie walczyć) albo `czeka` (nie zrobi kroku i nie uderzy). Żaden rzut nie wpływa na tekst: na kopii nie pada cios ani krąg, okazyjne ataki tylko zużywają reakcje, a linek nie ma, bo wróg o nich nie wie. Nasłuchującemu kopia rozgrywa marsz z początku rundy. Zamiar liczy się z wiedzą wroga, więc istota, której drużyna nie widzi, a która stoi mu na drodze, może go zmienić (`uderzy` na `podejdzie`), choć jej imię nigdy nie pada: zamiar mówi, co wróg naprawdę zrobi. Jest pusty u śpiących, czuwających i poddanych i wtedy, gdy wrogami nie gra bot.

**Krytyk w podpowiedzi.** Rachunek ciosu podaje szansę na trafienie krytyczne (`crit`, z iskrą `spark_crit`): 5% i 9%, a z cienia tyle, ile na trafienie.

## 9. Opowieść

Schemat danych: `core/content.blood`.

- **Kiedy gra szuka scen.** Przy każdej chwili z `Moment` sprawdza sceny w kolejności z pliku. Scena rusza, gdy zgadza się moment, wszystkie `if` i żaden `unless`. Skutki `do` wykonują się od razu, a rozmowa (`nodes`) czeka, aż skończy się trwająca. Scena bez `again` rusza raz i jest oznaczana jako odegrana, zanim wykonają się jej skutki.
- **Początek w środku opowieści.** `Setup.start` to lista do 50 skutków, które wykonują się tak jak w scenie, zamiast momentu `start`. Podróż nie woła wtedy scen wejścia: `enter` nadchodzi raz, po wszystkich skutkach, tam, gdzie stoi drużyna, a po rozmowie, którą zaczęły, dopiero po jej końcu. Gdy powalą całą drużynę, najpierw idzie klęska, a `enter` nadchodzi dopiero tam, gdzie drużyna się budzi; tak samo jest po momencie `start`. Skutek, który kończy opowieść, ucina resztę. Nazwy, liczby i teksty mają te same granice co w scenie (rozdz. 13), a błąd to odmowa z numerem skutku: „`start`, skutek 3: nieznany zegar `x`.” Gra wtedy się nie zaczyna. Bez `start` wszystko jest tak jak zawsze.
- **`talk` i `use`** wybierają tylko pierwszą pasującą scenę. `topic` jest napisem na przycisku: `Porozmawiaj: o bramie`, a bez niego stoi tam imię. Na liście jest jeden wpis na rozmówcę, którego drużyna zna i który ma pasującą scenę.
- **Z kim i skąd.** Z obcym rozmawia się z sąsiedniego pola. W bezpiecznym miejscu rozmawia się z każdym i skądkolwiek, także z bohaterem, który sam zaczyna: tak działa rozmowa przy świecy. Gdzie indziej towarzysze nie mają na to czasu.
- **Rozmowa** wstrzymuje turę i świat. Mówią w niej wszyscy przytomni bohaterowie na mapie, bez względu na odległość. Momenty, które nadejdą w jej trakcie, czekają w kolejce na jej koniec, a następna rozmowa zaczyna się przed nimi.
- **Rozmówca** to osoba z momentu `talk`, a w innych scenach pierwsza istota spoza drużyny, która się odezwie. Głos bez postaci, np. `Narrator`, liczy się dopiero wtedy, gdy w węźle nie mówi żadna istota.
- **Na ekranie** są kwestie ze skutku poprzedniej odpowiedzi i z bieżącego węzła, razem ze skutkami `say`. Stan trzyma je w `Talk`, więc odświeżona karta pokazuje to samo.
- **Odpowiedzi** z niespełnionym warunkiem i polem `locked` widać z powodem, bez niego są ukryte. Odpowiedź z `who` widać też z powodem `Nie ma tu: Mira.` albo `Mira leży.` Numer odpowiedzi to miejsce na liście w pliku.
- **`Dalej`** z numerem 0 to jedyna odpowiedź węzła, który nie ma odpowiedzi albo w którym żadnej nie da się teraz wybrać. Prowadzi do `next` węzła albo kończy rozmowę, więc nikt nie utknie.
- **Kto odpowiada:** bohater z `who`, wskazany w komendzie albo ten z najlepszą szansą.
- **`stakes`** zapisują wspomnienia od razu po wyborze, bez względu na wynik próby. Dziennik mówi tylko `Bran to zapamięta.` To samo zdanie nie zapisuje się u bohatera drugi raz.
- **Kolejność skutków odpowiedzi:** wspomnienia, próba, kwestie, `do`, przejście do `next`. Rachunek próby powstaje przed wspomnieniami: decyzja, która zraża Brana, odbierze jego pomoc dopiero w następnej próbie, bo inaczej podpowiedź by kłamała.
- **`play`** uruchamia scenę na tych samych warunkach co moment (`if`, `unless`, raz bez `again`). Naraz rozgrywa się najwyżej 8 scen uruchomionych jedna z drugiej: głębiej `play` nic nie robi, a momenty czekają w kolejce. Sceny, które bez końca budzą się nawzajem albo wołają po wiele razy, po 500 krokach kolejki albo 1000 skutkach milkną do końca czynności, żeby ktoś doszedł do głosu. Skutki ponad limit przepadają, a momenty, które nie dotyczą miejsca, np. spełniony cel albo upadek bohatera, poczekają do następnej czynności. Klęska obudzi wtedy drużynę od razu, a jej sceny zagrają potem.
- **Kolejność po czynności.** Gra robi po jednej rzeczy i za każdym razem zaczyna od początku listy:
  1. opowieść się skończyła: nic więcej się nie dzieje, a czekające momenty przepadają;
  2. trwa rozmowa: sprawdzają się tylko cele, a ich momenty idą na koniec kolejki;
  3. nikt z drużyny nie stoi: klęska;
  4. ktoś czeka w kolejce: odgrywa się jeden, najstarszy moment;
  5. cele;
  6. początek albo koniec walki, dołączający, następna tura.
- **Odłożony moment pamięta miejsce,** w którym nadszedł. `enter`, `zone`, `talk`, `use`, `battle_started`, `battle_won` i `round` przepadają, gdy drużyna jest już gdzie indziej. `start`, `down`, `rested`, `goal_done`, `clock` i `party_down` odgrywają się zawsze. Tak samo jest, gdy drużynę przeniesie jedna ze scen tego samego momentu: momenty miejsca nie szukają już następnych scen, a pozostałe szukają dalej.
- **Rzeczy i podróż w skutkach.** `light`, `open` i `reveal` dotyczą bieżącego miejsca. `open` zdejmuje zamek na dobre, a drzwi, w których ktoś stoi, nie zamknie. `travel`, także na inne wejście tego samego miejsca, przerywa resztę tego, co je wywołało: ciosu, czaru, odepchnięcia, okazyjnych ataków, kroku w strefy i skutku, który rani po kolei. Kończy też walkę bez zwycięstwa: leżący wstają z raną, wrogowie z opuszczonego miejsca wracają na posterunki, a poza tym zostaje ono takie, jakie było.
- **Pozostałe skutki.**
  - `tick` zatrzymuje zegar na `size` i na zerze; moment `clock` pada raz, w chwili zapełnienia.
  - `spawn` nie doda do miejsca trzydziestej trzeciej żywej istoty spoza drużyny. Pod identyfikatorem zajętym w tym miejscu, także przez kogoś zabitego albo usuniętego, przychodzi `gosc-2`, potem `gosc-3`. `remove`, `hurt` i `stand_down` dotyczą dokładnie podanego, więc `gosc-2` zostaje; wszystkich wrogów naraz odwołuje `stand_down` bez `unit`.
  - `join` stawia bohatera obok drużyny, a gdy jest tam pełno, na najbliższym wolnym polu; w walce od razu daje mu inicjatywę. `leave` nie zabierze ostatniego bohatera z mapy.
  - `hurt` z ujemną wartością leczy do maksimum i nie stawia leżących na nogi. `supply` nie schodzi poniżej zera, a iskier jest najwyżej 3.
  - `milestone` działa najwyżej do poziomu 2. `add_goal` o znanym identyfikatorze nic nie robi, a `drop_goal` nie skreśla spełnionego celu.
  - `stand_down` i `rouse` bez `unit` dotyczą wszystkich wrogów w miejscu; kto już odstąpił, rusza znów tylko wywołany wprost. `remove` nie dotyczy bohaterów, a mag zabrany z mapy zabiera ze sobą zapowiedź.
- **Warunek `down`:** bohater leży, a inna istota zginęła, poddała się albo znikła, także w innym miejscu. Kogo nigdy nie było, ten nie przegrał. `no_foes`: nikt w miejscu nie walczy ani nie nasłuchuje.
- **Cele** sprawdzają się po każdej komendzie i na początku rundy, w pętli, aż nic się nie zmieni: spełniony cel może dodać następny.
- **Zwycięstwo** `victory` pada samo tylko w scenariuszu bez `endings`: gdy jest co najmniej jeden cel, wszystkie są spełnione, a żadna rozmowa ani moment nie czeka.

## 10. Mistrz gry

`direct` wykonuje od 1 do 10 skutków po kolei; błąd w jednym cofa wszystkie. Każdy sprawdza się w stanie, który zostawiły poprzednie.

- Wolno: `say`, `spawn`, `stand_down`, `rouse`, `add_goal`, `finish_goal`, `drop_goal`, `set`, `add`, `tick`, `supply`, `light`, `open`, `reveal`, `noise`, `play`.
- Granice: kwestia do 400 znaków, cel do 120 i 10 warunków, imię i nazwa istoty do 60, identyfikator 1-60 znaków a-z, 0-9 i `-`, wartość i zmiana faktu oraz zegara od -999 do 999, świece i iskry od -1 do 2, siła hałasu od 1 do 12.
- Teksty nie mają znaków sterujących, końców wiersza ani znaków, które odwracają kierunek pisma.
- Warunki w `add_goal` muszą się móc zdarzyć: `at_least` nie większe od `at_most`, runda i `times` od 1 do 50, świece od 0 do 20. Sprzecznych par warunków gra nie szuka: taki cel zdejmuje `drop_goal`. Cel z pustym `done` jest dozwolony i czeka na `finish_goal`.
- Nieznana rzecz, strefa, scena, istota, zegar albo cel to odmowa, która wymienia, co można podać. To samo dotyczy warunków w `add_goal`. Cel, który już jest, i scena, która teraz nie ruszy, też są odmową: mistrz gry ma wiedzieć, że nic się nie stało.
- Nie wolno: `finish`, `travel`, `hurt`, `ignite`, `remove`, `remember`, `milestone`, `join`, `leave`. Mistrz gry nie rozstrzyga za gracza.
- `spawn` kosztuje `threat` z katalogu, wymaga wolnego pola poza wzrokiem drużyny, z którego da się do niej dojść (drzwi bez zamka nie przeszkadzają), i identyfikatora, którego nie używa żadna istota ani rzecz w żadnym miejscu, żaden cel ani scenariusz. Odmowa podaje najbliższe dobre pole. W jednym miejscu mieszczą się 32 żywe istoty spoza drużyny. Wrogiem może być tylko istota, która ma `threat`; postronny, także szkielet, nic nie kosztuje.
- Ostatniego niespełnionego celu nie można usunąć.

## 11. Boty

- **Kto gra.** Bohaterem gra człowiek albo agent, wrogami bot albo agent. Inne `control` to odmowa: `Wrogami gra bot albo agent.` albo `Bohaterem gra człowiek albo agent, nie bot.`
- Deterministyczne: ten sam stan daje tę samą czynność. Nie znają niczego, czego nie widzi ich strona.
- Wróg wybiera z ruchów i ciosów ten o najlepszym wyniku: szansa × obrażenia (z wrażliwością, nie więcej niż PW celu), premia za powalenie, kara za okazyjne ataki i drogę, dla strzelców premia za dystans, dla walczących wręcz za osaczenie. Omija ogień i światło go nie dziwi.
- Na poziomie „Opowieść” wybiera drugi najlepszy cios, jeśli jest. Na poziomie „Próba” ceni osaczenie cztery razy bardziej i skupia ataki na najciężej rannym.

**Bot drużyny** gra cały scenariusz w symulacji. Wie tyle, co drużyna: widziane istoty, poznane pola i rzeczy oraz czynności z podpowiedzi. Losuje własnym generatorem z ziarna gry, więc nie zmienia jej rzutów, a pamięta, czego próbował i którędy szedł.

- **W walce:** podnosi leżącego (chyba że ma on już 4 rany), rzuca Roztrzaskanie na co najmniej dwóch wrogów i żadnego towarzysza, skupia ciosy na rannych, schodzi z ognia i zapowiedzianych pól. Gdy zostało mu mniej niż jedna trzecia PW, a wrogom więcej, wychodzi znanymi schodami, ale tylko na pole, z którego naprawdę może wyjść (rozdz. 6, „Odwrót”); gdy takiego nie ma, zostaje i walczy. Gdy nikogo nie widać, idzie w mgłę, a potem przez kolejne odległe pola.
- **Talenty w walce.** Bierze czynność z talentu tylko wtedy, gdy jest lepsza od zwykłego ciosu:
  - Zimny płomień (z miejsca, bez podchodzenia): gasi ogień pod kimś z drużyny, podpala rzecz pod wrogiem, gdy nikt z drużyny nie stoi obok, zapala znicz do 5 pól od wroga ukrytego w ciemności.
  - Czytanie kości: najsilniejszy nierozpoznany wróg, który ma co najmniej 16 PW, o ile stoi co najmniej dwoje bohaterów. Najwyżej dwie próby na wroga, a iskra tylko przy szansie poniżej 80%, tak jak przy ciosie.
  - Rozkaz: gdy cios towarzysza jest wart więcej punktów niż najlepszy własny.
  - Linka: na pierwszym polu drogi do najbliższego wroga walczącego wręcz, gdy nie ma jeszcze żadnej. Tylko wtedy, gdy zostaje strzał z szansą poniżej 50% albo gdy wróg z co najmniej 16 PW, który umie bić tylko wręcz, nie stoi jeszcze przy nikim.
  - Kształt czaru: Roztrzaskanie liczy wtedy samych wrogów, więc leci też w tłok z towarzyszami.
  - Znikam: po ciosie odskakuje na pole najdalsze od wrogów, na które dojdzie bez okazyjnych ataków.
- **Poza walką** robi pierwszą rzecz, która jest do zrobienia: talent, odpoczynek (poniżej połowy PW; gdy brak świec, wraca do kaplicy), rozmowy, rzeczy i zamki, najbliższy skraj mgły, krótki spacer, nieznane schody, miejsca nieodwiedzone od ostatniej nowiny. Widzianych wrogów, którzy jeszcze nie walczą, w trzech grach na cztery zaczepia od razu, a w pozostałych dopiero po zwiedzeniu reszty. Do zasadzki liczy czterech najbliższych i tylko pola najwyżej o 3 droższe od najtańszego, z którego sięga cios. Kto ma Zimny płomień, raz próbuje każdego znicza, którego sięga z miejsca. Potem losuje między spacerem, powtórką, przepychaniem skrzyń, podpalaniem i noclegiem. W jasnym miejscu zapala pochodnię, gdy drogę zastawia coś palnego, a nie ma jej czym podpalić.
- **W rozmowie** losuje odpowiedź: próby mają podwójną wagę, a to, co już wybierał, coraz mniejszą.
- Czynności bez rzutu, po której nic się nie zmieniło, nie powtarza, dopóki drużyna nie dowie się czegoś nowego.

**Symulacja** to 200 gier. Każdą można rozgrywać po kawałku, a raport nie zależy od podziału ani od kolejności gier. Gra utknęła po 4000 komendach albo po 200 z rzędu, po których stan był już wcześniej taki sam. Położenie istot, licznik powyżej 9 i kolejna rana powyżej czwartej nie są zmianą, bo inaczej chodzenie w kółko wyglądałoby na postęp. Gra jest zapętlona, gdy sceny choć raz zamilkły (rozdz. 9). Starcie to wygrana (`battle_won` albo koniec opowieści, gdy nikt już nie walczy), odwrót (drużyna opuściła miejsce), klęska albo zgubiony trop.

## 12. Kontrakty, których łatwo nie dotrzymać

1. Ten sam scenariusz, `Setup` i lista komend dają identyczny skrót stanu natywnie i w WASM.
2. Odrzucona komenda nie zmienia niczego, nawet generatora liczb losowych.
3. Kolejność rzutów jest częścią zasad: k20 (przy iskrze dwa), potem obrażenia tylko po trafieniu; inicjatywa w kolejności listy istot.
4. `seen` w zdarzeniu mówi, czy drużyna je widziała. Klient, dziennik gracza i agent drużyny nie dostają reszty.
5. Każdy krok marszu po kolei: kolizja, okazyjne ataki, przesunięcie, ogień, światło i wzrok, strefy, przerwanie. Wróg przed kolizją otwiera drzwi.
6. Przybysz z wyższą inicjatywą nie odbiera nikomu trwającej tury.
7. Dwa skutki z jednej komendy mogą zależeć od siebie: `[spawn b, add_goal „pokonaj b”]` jest poprawne.

## 13. Granice scenariusza

Sprawdza je `review`, zanim ktokolwiek zbuduje świat: poza nimi rdzeń zjada całą pamięć albo się przepełnia. Zwraca wszystko naraz. **Błąd** znaczy, że nie da się grać albo scenariusz powołuje się na coś, czego nie ma. **Uwaga** zaczyna się od `Uwaga:` i mówi o czymś martwym: gra się, a scenariusz wolno zapisać. `playable` mówi, czy są same uwagi.

- Mapa od 8 do 32 pól w każdą stronę; od 1 do 12 miejsc i od 1 do 4 bohaterów.
- W miejscu najwyżej 16 istot i 64 rzeczy, licząc te ze znaków mapy. Scen najwyżej 200.
- `candles` 0-20, `sparks` 0-3, `director_budget` 0-50, `lock` i `hidden` 0-30, rozmiar zegara 2-12.
- Teksty: wstęp do 600 znaków, kwestia i epilog do 400, `about` do 300, odpowiedź i wspomnienie (`stakes`, `remember`) do 160, cel i powód `locked` do 120, a do 60 wszystko, co jest nazwą: tytuł, imię, istota (także ze `spawn`), rzecz, miejsce, wartość, zegar, `topic`, okoliczność i `who`. Obowiązują je te same znaki co w rozdz. 10. Imię bohatera i nazwa miejsca nie mogą być puste.
- `hidden` mają tylko drzwi, skrzynia, grobowiec, schody, dźwignia, ołtarz i inskrypcja. Skrzynie, beczka, oliwa, pajęczyna i znicz działają same z siebie (płoną, zasłaniają, świecą), więc ukryte zdradzałyby się skutkiem.
- Identyfikatory i nazwy faktów, także w warunkach, jak w rozdz. 10; istoty i bohaterowie nie powtarzają się w całym scenariuszu, a wejścia, strefy i rzeczy w jednym miejscu. Rzecz nie ma identyfikatora istoty, a `spawn` nie bierze identyfikatora bohatera ani rzeczy.
- Próg próby 5-20, okoliczność od -20 do 20, siła hałasu 1-12, runda i `times` 1-50.
- `stand_down` i `rouse` wskazujące kogoś, kto nie jest wrogiem, dostają uwagę: silnik go pomija.
- Pole rzeczy, z którym przy jej rodzaju nic się nie dzieje, dostaje uwagę: `lit` poza zniczem, `open` i `lock` poza drzwiami, skrzynią i grobowcem, `to` i `entry` poza schodami.
- Każde miejsce ma wejście. Wejścia, rzeczy, istoty i całe strefy leżą na mapie, nie na ścianie, a istoty i rzeczy każda na swoim polu; wejście może być na schodach. Pola w skutkach `spawn`, `ignite` i `noise` (także w rozmowach) leżą na mapie miejsca, w którym rusza scena, a gdy nie wynika ono z jej momentu, na którejkolwiek.
- Próba ma `fail`, a z każdego węzła rozmowy da się dojść do jej końca.
- Sceny bez warunków nie wołają się w kółko (także przez `play` w rozmowie, w której nie ma innej odpowiedzi), nie przenoszą drużyny tam i z powrotem, nie przekraczają limitu skutków i nie zamykają schodów rozmową, która wraca za każdym razem. Pętle z warunkami i takie, w których każda z kilku odpowiedzi prowadzi do tego samego `play`, wychodzą dopiero w próbnych grach.
- Opowieść ma osiągalny koniec: scenę z `finish`, a bez `endings` komplet celów do spełnienia.
- Osiągalność liczy się z góry: każda próba może się udać, zamek puścić, a skrzynie ustąpić. Ukrytą rzecz znajduje najlepsza czujność w drużynie albo skutek `reveal`. Ukryte drzwi może też otworzyć skutek `open`, a scena wołana przez `play` działa tam, gdzie ją zawołano. Cele, które czekają na siebie nawzajem, nie spełnią się nigdy. Co mimo to jest nieosiągalne (miejsce, pole, rzecz, istota, strefa, scena, węzeł, zakończenie, cel), dostaje uwagę. Sprawdza się to dopiero w scenariuszu bez błędów, bo z jednej literówki wynikałoby, że połowa opowieści jest martwa.
