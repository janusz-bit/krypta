# Krypta: projekt gry

Ten dokument stosuje „Przepis na drużynowe RPG” do Krypty. Numery kroków odsyłają do przepisu.
Dokładne reguły i liczby są w [zasady.md](zasady.md), ekrany w [interfejs.md](interfejs.md), a podział kodu w [architektura.md](architektura.md).

## Profil

| Parametr | Decyzja |
|---|---|
| Dominanta | taktyczne RPG z wyraźnym sporem w drużynie: 45% konflikt, 30% rozmowa i decyzje, 25% eksploracja |
| Prezentacja | kamera nad makietą krypty w 3D, portrety i tekst |
| Czas | swobodna eksploracja, walka w turach według inicjatywy |
| Tryb | jeden gracz; przy tym samym stole może usiąść agent AI jako bohater, wrogowie albo mistrz gry |
| Skala | mała gra: ok. 2 godziny, jedna krypta z kaplicą nad nią, 3 bohaterów, 5 starć, 2 progi rozwoju |

**Rdzeń w jednym zdaniu.** Troje ludzi o sprzecznych wartościach schodzi pod kaplicę, gdzie światło, ogień i hałas działają na wszystkich tak samo, a krypta pamięta, co jej zrobili.

**Co gracz ma pomyśleć:** „To był mój pomysł” (światło, ogień, hałas), „Nie wyszło, ale robi się ciekawiej” (porażka zmienia sytuację i daje iskrę), „Bran mi tego nie zapomni” (drużyna pamięta decyzje).

## Pięć decyzji fundamentowych (rozdz. 3)

1. **Emergencja i progresja.** Cztery głębokie systemy: światło, ogień, hałas i pozycja. Nic ponadto. Opowieść jest ułożona ręcznie, ale sceny pytają o fakty, a nie o etap zadania.
2. **Symetria.** Światło, ogień, osłona, osaczenie i okazyjne ataki działają tak samo na obie strony. Asymetryczne są role wrogów, zawsze zapowiedziane na ekranie.
3. **Bez ślepych zaułków.** Prawdę o komorze da się poznać z czterech tropów, a do finału prowadzą trzy drogi. Każda postać może zginąć; jej wiedzę ma też inne źródło.
4. **Pamięć to fakty.** `fact`, zegary i lista „Pamięta” u każdego bohatera. Nie ma liczb sympatii ani paska dobra i zła.
5. **Drużyna równorzędna.** Nie ma głównego bohatera. Gracz prowadzi wszystkich: razem albo osobno. Każdego może oddać agentowi.

## Kroki przepisu w Krypcie

| Krok | Rozwiązanie | Kiedy gotowe |
|---|---|---|
| 1. Rozstrzyganie | jedna reguła: k20 + premia + okoliczności ≥ próg; ta sama karta próby dla ciosu, zamka i rozmowy | tester mówi jednym zdaniem, od czego zależał wynik |
| 2. Świat | rzeczy mają rodzaj i cechy (palna, świeci, zasłania, daje osłonę); pięć uniwersalnych czasowników: idź, użyj, pomóż, odepchnij, rzuć kamyk | w sali testowej są co najmniej trzy wyjścia z tej samej sytuacji; pilnuje tego test |
| 3. Pamięć | wspólny język warunków i skutków dla scen, rozmów, celów i mistrza gry | 200 symulacji daje różne stany świata i żadna nie grzęźnie |
| 4. Filary | każda z pięciu cech działa w walce, w terenie i w rozmowie | tabela w zasadach nie ma pustych pól |
| 5. Konflikt | jedna akcja na turę, osaczenie, osłona, odpychanie, zapowiedziane ciosy, powalenie i odwrót | każde starcie da się streścić jednym pytaniem taktycznym (niżej) |
| 6. Przestrzeń | małe, gęste mapy z kilkoma wejściami, pętlami i światłem jako punktem orientacyjnym | gracz bez znaczników wie, dokąd iść |
| 7. Rozmowy | sukces, sukces z kosztem i porażka, która popycha sprawę dalej | po nieudanym teście jest co grać |
| 8. Drużyna | wartości: przysięga, prawda, wolność; przed wyborem widać, kogo sprawa dotyczy, a nie co pomyśli | gracz pyta „co na to Mira?” |
| 9. Ekonomia | świece: krótki postój spala jedną; nocleg w kaplicy odnawia wszystko, ale przesuwa jawny zegar | powrót do kaplicy jest nagrodą, a zegar nie kłamie |
| 10. Rozwój | dwa progi, na każdym jeden z dwóch talentów, które zmieniają regułę; zmiana w kaplicy jest darmowa | po wyborze gracz ma plan na następną scenę |
| 11. Makrostruktura | kaplica i wyprawy, zbieżność w finale | zawsze są dwie lub trzy drogi, a punkt bez powrotu jest nazwany |
| 12. Wdrożenie | jedna wskazówka naraz, znika po wykonaniu | pierwsze dziesięć minut według tabeli w [interfejs.md](interfejs.md) |
| 13. Kalibracja | boty rozgrywają cały scenariusz; wyzwanie jest oddzielone od dostępności | cele liczbowe na końcu tego dokumentu |

## Kampania „Ostatnia warta”

**Pytanie:** czy przysięga wiąże, jeśli złożono ją na kłamstwie?

**Co się stało.** Sto lat temu przez Zawilec przeszła zaraza. Chorych zamurowano w komorze pod kaplicą, a ośmiu strażników przysięgło, że nikt nie wejdzie i nikt nie wyjdzie, dopóki pali się gromnica. Powiedziano im, że za murem są już tylko zmarli. Nie byli. Strażnicy umarli na posterunku i trzymają wartę do dziś. Trzy noce temu gromnica zniknęła. Od tej pory spod posadzki słychać kroki, a zza muru pukanie.

**Strony.** Stróże pod kapitanem Witem chcą dotrzymać przysięgi. Wieś, czyli wójt Sobek, chce ciszy i żadnych pytań. Zamurowani chcą, żeby ktoś wymówił ich imiona.

| Bohater | Rola | Broni | Sekret i osobista stawka |
|---|---|---|---|
| **Bran**, były strażnik bramy | tarcza, odpychanie, zasłona | przysięgi | na rozkaz nie otworzył bramy uciekającym ludziom; musi wierzyć, że rozkaz miał sens |
| **Ilsa**, kronikarka i mag | ogień, obszar, wiedza | prawdy | kronikę, która nazywa żywych zmarłymi, pisał jej pradziad |
| **Mira**, łotrzyk | zamki, cień, cios w osaczonego | wolności | to ona ukradła gromnicę na zlecenie wójta i wróciła, gdy usłyszała za murem dziecko; niedopałek ma w torbie |

Zaczynają Bran i Ilsa. Mira dołącza w pierwszym zejściu.

**Ośmiu strażników.** W kruchcie strażnik bez hełmu, strażnik w kapturze, strażnik z kluczem, strażnik z łukiem i strażnik celi, w sali stróżów łucznik, strażnik przy skrzyniach i Odźwierny. Kapitan Wit jest dziewiąty i czeka przy murze; stąd dziewięć prycz, z których jedna jest nietknięta. Pachołek i kucharz niczego nie przysięgali. Zamurowanych było czterdzieści jeden osób, a list podpisał wójt Walenty Sobek, pradziad obecnego.

**Miejsca i starcia**

| Miejsce | Pytanie taktyczne albo rola |
|---|---|
| Kaplica (bezpieczna) | nocleg, talenty, rozmowy przy świecy, wójt, pusty ołtarz |
| Kruchta, prolog | dwóch śpiących, a za nimi dwóch strażników w wąskim przejściu i rozlana oliwa: zwabić, podpalić czy obejść? |
| Sala stróżów | łucznik za skrzyniami trzyma korytarz pod ostrzałem: spalić osłonę, zgasić znicz czy obejść bokiem? |
| Skryptorium | mag podnosi poległych, dopóki palą się trzy znicze: kto gasi, a kto trzyma linię? |
| Ossuarium | wyprowadzić grabarza Macieja i nie obudzić śpiących |
| Mur, finał | kapitan osłania strażników, dopóki stoi przy murze: odciągnąć go czy dać mu powód, by odszedł? |

**Połączenia.** Kaplica ↔ kruchta ↔ sala stróżów ↔ skryptorium i ossuarium. Do muru prowadzą trzy drogi: brama Odźwiernego w sali stróżów, pieczęć w skryptorium i szczelina w ossuarium.

**Cztery tropy prawdy:** zeznanie Odźwiernego (słowo), kronika w skryptorium (wiedza), dziecięce rysunki po drugiej stronie szczeliny (czujność), list wójta w zamkniętej skrzyni (zwinność). W finale wystarczy jeden, dwa dają łatwiejszą próbę.

**Zegar „Mur pęka” 0/3.** Przesuwa się po każdym noclegu i po klęsce drużyny. Gracz widzi go cały czas. Pełny zegar nie kończy gry: mur puszcza, a finał zaczyna się bez rozmowy.

**Dylematy, które dzielą drużynę**

1. Mira w celi: wypuścić od razu, najpierw wypytać czy zostawić do powrotu.
2. Odźwierny przepuści tylko tego, kto przysięgnie nie podchodzić do muru: skłamać, odmówić czy dotrzymać.
3. Kronika: pokazać wsi, ukryć czy spalić.
4. Wyznanie Miry przy świecy: wydać ją, wybaczyć czy użyć niedopałka.
5. Finał przy murze.

**Zakończenia**

- **Nowa warta** (przysięga): gromnica znowu się pali, ktoś żywy przejmuje wartę.
- **Imiona** (prawda): Ilsa czyta imiona zamurowanych, strażnicy sami rozbierają mur, a wieś musi z tym żyć.
- **Zgaszone światło** (wolność): niedopałek gaśnie na zawsze, przysięga nikogo nie trzyma, komora stoi otworem.
- **Cisza siłą**: kapitan pada, a warta przechodzi na tego, kto zadał cios.
- **Mur puścił**: nikt nie zdążył zdecydować.

Epilog składa się z faktów: los Miry, Macieja, wójta, kroniki i tego, co kto zapamiętał.

**Świece.** Drużyna zaczyna bez świec, bo wójt wykupił wszystkie we wsi. Pierwsze ma on sam i kupuje nimi ciszę, jedna leży w sypialni stróżów. Dopóki ich nie ma, zdrowie oddaje tylko nocleg, a on kosztuje zegar.

### Pierwsza połowa: co jest w pliku

`scenarios/ostatnia-warta.json` ma kruchtę, kaplicę i salę stróżów, dylematy 1, 2 i 4 oraz dwa tropy: list i zeznanie. Źródłem jest JSON.

| Przeszkoda | Wyjścia |
|---|---|
| krata | zamek (zwinność 12), wyważenie (hałas 8 budzi śpiących), ukryta dźwignia (czujność) |
| strażnicy w kruchcie | kamyk zwabia ich na oliwę, oliwa płonie, a dołem przez gruz da się ich ominąć osobno i bez pochodni |
| łucznik w sali | spalić skrzynie, zgasić znicz (z bliska albo Zimnym płomieniem), obejść sypialnią |
| brama | przysięga szczera albo kłamliwa (słowo 13), odmowa i noc, prawda po znalezieniu tropu (słowo 14), słowo z dylematu 4, siła (próg 28) albo ogień, luźna płyta, o której wie Mira |

**Co zmienia każda odpowiedź dylematu**

| Dylemat | Odpowiedź | Później słychać | Później można |
|---|---|---|---|
| 1. Mira w celi | otworzyć od razu | „Będzie rabat”, Bran o swojej bramie | usłyszeć wyznanie już przy pierwszej wizycie w kaplicy |
| | najpierw wypytać | „A wy pytaliście przez drzwi” | po udanej próbie zacząć rozmowę o torbie i mieć +2, gdy pytacie wójta o gromnicę |
| | zostawić | „Pierwsze pamiętam lepiej” | mieć +2 w rozmowie o pukaniu, bo Mira zna jego rytm |
| 2. Przysięga | przysiąc szczerze | Bran staje przed murem: „Dałem słowo” | przejść od razu |
| | skłamać | „Uwierzył nam. To było najgorsze” | przejść od razu; z kosztem zostaje zastaw, a przyłapani wracają po nocy z −2 |
| | odmówić | Odźwierny o odmowie | przejść po nocy bez żadnego słowa |
| | powiedzieć prawdę | „Nie pytał kapitana, tylko siebie” | z tropem przejść od razu; gdy nie uwierzy, po nocy liczenia |
| 4. Wyznanie Miry | wydać | „Układam cennik”; niedopałek ma wójt | powiedzieć Odźwiernemu, że gromnicę zabrał wójt (słowo 14); może wezwać wójta na dół |
| | wybaczyć | „Teraz nikt nie kazał”; niedopałek ma Mira | znaleźć luźną płytę, a Mira może przyznać się Odźwiernemu; płaci obietnicą, że wróci do celi pierwsza |
| | zabrać niedopałek | „Leży w notesie, między wtorkiem a środą”; ma go Ilsa | poświecić Odźwiernemu i uspokoić całą salę; niedopałek robi się krótszy |

Żadna droga przez bramę nie jest darmowa: każda kosztuje noc, próbę, rzecz albo czyjąś wartość, a cena pada w rozmowie, zanim gracz wybierze. Trzy słowa z dylematu 4 i prawda stoją za odpowiedzią „Zanim przysięgniemy, posłuchajcie.”, bo na ekranie mieszczą się cztery odpowiedzi.

**Kto może zginąć.** Więźniarka, wójt i Odźwierny giną od czaru drużyny. Każda scena i kwestia, która zakłada, że żyją, ma `down` w `unless`, a `gone_tests` sprawdza to na dwa sposoby: czyta warunki każdego zdania w pliku i dogrywa takie gry do końca.

**Fakty.** Fakt bez wpisu w ostatniej kolumnie czeka na drugą połowę. Test pilnuje, że żadnego tu nie brakuje.

| Fakt | Znaczenie | Ustawia | Pyta o niego |
|---|---|---|---|
| `kaplica` | drużyna była już w kaplicy | `pierwsza-kaplica` | klęska, `glos-z-gory` |
| `przyniesieni` | do kaplicy trafili przez klęskę | `kleska-przed-kaplica` | powitanie wójta |
| `przytrzymali` | stróże pozwolili wójtowi wynieść drużynę | `znowu-na-schodach` | |
| `noce` | ile nocy przespano | `noc` | poranki, Odźwierny (liczy noce po ciemku) |
| `tablica` | znają słowa przysięgi | `tablica` | zeznanie: +2 |
| `cela` | rozmawiali już przez drzwi celi | `cela` | głos zza drzwi |
| `mira` | jak dołączyła: 1 od razu, 2 po pytaniach, 3 zostawiona i zabrana później | rozmowy przy celi | Bran, Mira, epilog |
| `zostawiona` | kazali jej czekać | `cela` | powrót do celi, Bran |
| `zaciety` | próba otwarcia zamka się nie udała | `cela` | kwestia po otwarciu |
| `pytali` | zapytali Mirę, za co siedzi, zanim otworzyli | `cela` | `mira-po-pytaniach`, `mira-od-reki` |
| `torba` | zauważyli, że Mira coś ukrywa | `cela` | wstęp do wyznania, rozmowa o gromnicy: +2 |
| `rytm` | Mira zna rytm pukania | `mira-zapamieta` | zeznanie: +2 |
| `zwierzenie` | Mira jest gotowa mówić | otwarcie od razu, `torba`, noc albo wskazanie przez wójta | `wyznanie` |
| `wyznanie` | odpowiedź na dylemat 4: 1 wydana, 2 wybaczona, 3 niedopałek zabrany | `wyznanie` | Odźwierny, Mira, wójt, epilog |
| `niedopalek` | kto ma niedopałek: 1 Mira, 2 drużyna (Ilsa), 3 wójt | `wyznanie` | |
| `nadpalony` | poświecili niedopałkiem Odźwiernemu, więc jest krótszy | `odzwierny` | |
| `po-wyznaniu` | Mira powiedziała, co dalej; po wybaczeniu także o luźnej płycie | `mira-po-wyznaniu` | `plyta` |
| `cisza` | 1 sprzedana za świece, 2 odmówiona | `pierwsza-kaplica` | wójt, Ilsa, epilog |
| `urazony` | wójt się obraził i ma już tylko jedną świecę | `pierwsza-kaplica` | cena ciszy, Ilsa |
| `ucieta` | widzieli ucięty knot | `swiecznik` | rozmowa o gromnicy: +2 |
| `podejrzenie` | wiadomo, że gromnicę ktoś zgasił | świecznik, wójt, wyznanie | `wojt-o-gromnicy` |
| `wojt-przyznal` | wójt przyznał, że kazał ją zgasić | `wojt-o-gromnicy` | wyznanie |
| `wskazal` | przyparty wójt wskazał na Mirę (tylko gdy ona tu jest) | `wojt-o-gromnicy` | wstęp do wyznania |
| `wojt-powie` | 1 sam powie wsi, 2 zostaje między nimi | `wojt-o-gromnicy` | epilog |
| `wojt-wie` | wójt widział list pradziada | `wojt-o-liscie` | |
| `prycze` | policzyli prycze | `sypialnia` | wójt |
| `tropy` | ile tropów prawdy mają, na razie 0-2 | kufer, zeznanie | brama, Ilsa, Bran, epilog, cel `pukanie` |
| `trop-list` | mają list wójta | `kufer` | wójt, Ilsa, zeznanie: +4 |
| `trop-zeznanie` | Odźwierny opowiedział o pukaniu | `odzwierny` | Ilsa, scena za bramą |
| `piosenka` | słyszeli, jak śpiewa, żeby nie słyszeć | `odzwierny` | zeznanie: śpiew do końca zamiast próby |
| `uslyszal` | powiedzieli mu prawdę, a on musi to policzyć | `odzwierny` | `odzwierny-mysli`, `po-nocy-prawdy` |
| `wojt-wezwany` | Odźwierny chce rozmawiać z wójtem | `odzwierny` | `odzwierny`: to samo słowo nie działa drugi raz |
| `zakladniczka` | Mira obiecała wrócić do celi pierwsza | `odzwierny` | epilog |
| `raport` | Odźwierny zameldował się już raz | `odzwierny` | jego powitanie |
| `przysiega` | przysięgli, że nie podejdą do muru | `odzwierny` | Bran, Odźwierny, epilog |
| `szczera` | mówili to poważnie; bez niej przysięga była kłamstwem | `odzwierny` | Bran, epilog |
| `zastaw` | Odźwierny wziął świecę albo ich imiona | `odzwierny` | |
| `przylapani` | złapał ich na kłamstwie | `odzwierny` | następna próba: −2, `odzwierny-mysli`, `po-nocy` |
| `odmowa` | odmówili przysięgi | `odzwierny` | `po-nocy`, `odzwierny-mysli` |
| `czeka` | Odźwierny odłożył sprawę do rana | `odzwierny`, zdejmuje `noc` | `odzwierny-mysli`, `po-nocy`, `po-nocy-prawdy` |
| `brama` | jak ją otwarto: 1 przysięga, 2 prawda albo odmowa, 3 słowo z dylematu 4, 4 siła, 5 śmierć Odźwiernego; 0 zamknięta albo ominięta | rozmowy i sceny bramy | Bran, Odźwierny |
| `odpukali` | odpukali zza bramy | `za-brama` | epilog |
| `klotnia` | po pierwszej nocy: 1 nie wtrącali się, 2 racja Brana, 3 racja Ilsy | `klotnia` | Ilsa |
| `brama-brana` | co usłyszał Bran: 1 to nie twoja wina, 2 mogłeś otworzyć, 3 milczenie | `bran-o-bramie` | |
| `pradziad` | 1 sprawdzą kronikę, 2 może ktoś kazał tak napisać | `ilsa-o-kronice` | |
| `imiona-warty` | Ilsa obiecała zapisać imiona ośmiu | `bran-o-warcie` | |

**Co zdejmie druga połowa**

- Zakończenia `za-brama` i `mur-puscil` są zastępcze, razem z epilogiem w `endings`.
- Scena `za-brama` kończy grę, gdy cała drużyna stanie za bramą. Zostają rozmowa i `odpukali`, a zamiast `finish` drużyna idzie do muru.
- Scena `mur-puscil` kończy grę, gdy zegar dojdzie do 3 z 3. Ma ustawić fakt i zacząć finał bez rozmowy.
- Cel `brama` dostaje następny, a w sali stróżów dochodzą schody do skryptorium i ossuarium.
- `przysiega` i `szczera` rozlicza mur, a `niedopalek` mówi, kogo trzeba o niego prosić. `zakladniczka`, `nadpalony` i `wojt-wezwany` to długi zaciągnięte przy bramie.

**Osobne misje.** „Krypta stróżów” i „Relikwia pod ołtarzem” zostają jako krótkie scenariusze w nowym formacie, z tymi samymi mapami, imionami i tekstami.

## Cele kalibracji

Mierzy je symulacja botów na poziomie „Wyprawa”; człowiek zwykle radzi sobie lepiej.

- Każda symulacja kampanii kończy się zakończeniem. Zero zapętleń na 200 gier.
- Każde zakończenie i każda scena pojawia się w co najmniej jednej z 200 gier.
- Pojedyncze starcie bot wygrywa w 55-85% gier. Klęska prowadzi dalej, nigdy do ekranu końca.
- Żadna strategia (sam ogień, sam hałas, sama walka wręcz) nie wygrywa częściej niż zwykły bot o więcej niż 10 punktów.
- Do finału dochodzi się średnio po 1-2 noclegach.

Testy z ludźmi, których nie zastąpi symulacja, są w [MANUAL_CHECKS.md](MANUAL_CHECKS.md).
