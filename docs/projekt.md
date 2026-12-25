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

**Ośmiu strażników.** W kruchcie strażnik bez hełmu, strażnik w kapturze, strażnik z kluczem, strażnik z łukiem i strażnik celi, w sali stróżów łucznik, strażnik przy skrzyniach i Odźwierny. Kapitan Wit jest dziewiąty i czeka przy murze; stąd dziewięć prycz, z których jedna jest nietknięta. Pachołek i kucharz niczego nie przysięgali. Zamurowanych było czterdzieści jeden osób, a list podpisał wójt Walenty Sobek, pradziad obecnego. Sześciu ze wsi, którzy trzeciej nocy przyszli po swoich (Kosowie, Bąkowie, młynarz i parobek), leży w skryptorium; to nie strażnicy.

**Miejsca i starcia**

| Miejsce | Pytanie taktyczne albo rola |
|---|---|
| Kaplica (bezpieczna) | nocleg, talenty, rozmowy przy świecy, wójt, pusty ołtarz |
| Kruchta, prolog | dwóch śpiących, a za nimi dwóch strażników w wąskim przejściu i rozlana oliwa: zwabić, podpalić czy obejść? |
| Sala stróżów | łucznik za skrzyniami trzyma korytarz pod ostrzałem: spalić osłonę, zgasić znicz czy obejść bokiem? |
| Skryptorium | skryba, pradziad Ilsy, podnosi poległych, dopóki palą się trzy znicze: kto gasi, a kto trzyma linię? |
| Ossuarium | wyprowadzić grabarza Macieja i nie obudzić śpiących |
| Mur, finał | kapitan osłania strażników, dopóki stoi przy murze: odciągnąć go czy dać mu powód, by odszedł? |

**Połączenia.** Kaplica ↔ kruchta ↔ sala stróżów ↔ skryptorium i ossuarium. Do muru prowadzą trzy drogi bez powrotu: brama Odźwiernego w sali stróżów, pieczęć w skryptorium i wyłom za szparą w ossuarium.

**Cztery tropy prawdy:** zeznanie Odźwiernego (słowo), kronika w skryptorium (wiedza), dziecięce rysunki po drugiej stronie szpary (czujność), list wójta w zamkniętej skrzyni (zwinność). W finale wystarczy jeden, dwa dają łatwiejszą próbę.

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
- **Cisza siłą**: kapitan pada, a warta przechodzi na tego, kto podniesie jego róg.
- **Mur puścił**: nikt nie zdążył zdecydować.

Epilog składa się z faktów: siedem zdań, zawsze po jednym o zakończeniu, Mirze, Macieju, wójcie, kronice, Branie i Ilsie. Zdanie wybiera pierwszy spełniony warunek z listy, więc żaden temat nie wypada i żaden się nie powtarza.

**Świece.** Drużyna zaczyna bez świec, bo wójt wykupił wszystkie we wsi. Pierwsze ma on sam i kupuje nimi ciszę, jedna leży w sypialni stróżów, jedna w skrzynce kopisty. Dopóki ich nie ma, zdrowie oddaje tylko nocleg, a on kosztuje zegar.

### Co jest w pliku

Źródłem jest `scenarios/ostatnia-warta.json`: sześć miejsc, pięć dylematów, cztery tropy i pięć zakończeń.

| Przeszkoda | Wyjścia |
|---|---|
| krata | zamek (zwinność 12), wyważenie (hałas 8 budzi śpiących), ukryta dźwignia (czujność) |
| strażnicy w kruchcie | kamyk zwabia ich na oliwę, oliwa płonie, a dołem przez gruz da się ich ominąć osobno i bez pochodni |
| łucznik w sali | spalić skrzynie, zgasić znicz (z bliska albo Zimnym płomieniem), obejść sypialnią |
| skryba | gaszenie zniczy (ręką, Zimnym płomieniem, Roztrzaskaniem), dokończenie dyktanda (wiedza 14), kronika spod ręki (zwinność 13), siła. Z każdego grobu wstaje dwóch, co drugą rundę, dopóki pali się jego znicz |
| pieczęć | formuła (wiedza 12) albo drzwi (próg 16); do schodów za nimi nie sięga się przez ścianę |
| śpiący w ossuarium | dołem i osobno, bo krok po gruzie i marsz ich budzą; dzwonek zabiera wszystkich na drugi koniec, a wracają potem na posterunki; siłą, tylko że dobicie śpiącego Bran zapamięta |
| wyłom | widać go po przepisaniu imion przy szparze albo po rozmowie z uratowanym Maciejem |
| niedopałek | ma go Mira (wyjmie go pod murem), drużyna albo wójt: prośba (słowo 14), świeca za świecę, zamek szuflady (13) albo sam wójt, gdy zejdzie pod mur. Po śmierci więźniarki leży w jej torbie |
| kapitan | prawda przy ludziach (słowo 15), światło, walka; w trzeciej rundzie słucha znowu |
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

| 3. Kronika | pokazać wsi | wójt: „Dziwnie się to mówi. Lżej” | mieć +2 u Wita i +2, gdy prosicie wójta, żeby zszedł |
| | schować | wójt: „niech tę torbę trzyma zapiętą” | mieć +4, gdy prosicie wójta o niedopałek, i −2 u Wita, bo „na górze nikt nie wie” |
| | spalić | wójt o popiele w puszce | czytać imiona tylko wtedy, gdy zna się je ze ściany w ossuarium albo od Macieja |

**Długi zaciągnięte przy bramie** wracają przed finałem albo w nim.

| Dług | Gdzie się rozlicza |
|---|---|
| przysięga szczera (`przysiega` 1, `szczera`) | dotrzymana: Odźwierny niesie światło pod mur i opowieść kończy się Nową wartą bez ostatniej sali; złamana (`zlamana`): Bran mówi to przed schodami, a u Wita jest −2 |
| przysięga kłamliwa (`przysiega` 2) | Wit o niej wie: −4 do prawdy, a Nowa warta wymaga próby (słowo 12) |
| `zastaw` | Wit oddaje go przy Nowej warcie |
| `odmowa`, `przylapani` | Wit mówi o nich na powitanie: +2 i −2 |
| `zakladniczka` | rozmowa z Mirą w kaplicy (`obietnica`) i epilog |
| `wojt-wezwany` | rozmowa z wójtem w kaplicy (`wezwanie`): może zejść pod mur, przynieść niedopałek i przejąć wartę |
| `nadpalony` | niedopałek jest krótszy, a uspokojeni w sali nie przychodzą na róg |

**Kto stoi przy murze.** Wit zwołuje rogiem tych, których drużyna zna: łucznika i strażnika przy skrzyniach z sali oraz strażnika z kluczem z kruchty. Pokonani wracają z 8 PW zamiast 13, ominięci cali, a uspokojonych światłem zastępuje strażnik z łukiem z kruchty.

**Zakończenia i drogi do nich**

| Zakończenie | Czego trzeba | Którędy |
|---|---|---|
| Nowa warta | niedopałka i kogoś żywego | światło u Wita, potem Bran, Ilsa, Mira albo wójt; albo dotrzymana przysięga i Odźwierny |
| Imiona | jednego tropu | prawda u Wita, potem lista (kronika, ściana, Maciej) albo jedno pytanie zza muru |
| Zgaszone światło | niedopałka | światło u Wita i zgaszenie go na jego oczach |
| Cisza siłą | zwycięstwa | Wit pada, a róg podnosi wskazany bohater |
| Mur puścił | zegara 3/3 | mur zabiera drużynę pod siebie z każdego miejsca, a walka zaczyna się bez rozmowy |

**Macierz.** Dla każdego z czterech tropów z osobna i każdego z trzech miejsc niedopałka (Mira, drużyna, wójt) test dochodzi czynnościami gracza do czterech pierwszych zakończeń. Bez Miry zostają Imiona i Cisza siłą, a gdy więźniarka zginęła, także oba zakończenia ze światłem.

**Kto może zginąć.** Więźniarka, wójt, Odźwierny, Maciej, skryba i Wit giną od ognia drużyny. Każda scena i kwestia, która zakłada, że żyją, ma `down` w `unless`, a `gone_tests` sprawdza to na dwa sposoby: czyta warunki każdego zdania w pliku i dogrywa takie gry do końca.

**Fakty.** Każdy ktoś ustawia i o każdy ktoś pyta. Test pilnuje obu stron i tego, że żadnego tu nie brakuje.

| Fakt | Znaczenie | Ustawia | Pyta o niego |
|---|---|---|---|
| `kaplica` | drużyna była już w kaplicy | `pierwsza-kaplica` | klęska, `glos-z-gory` |
| `przyniesieni` | do kaplicy trafili przez klęskę | `kleska-przed-kaplica` | powitanie wójta |
| `przytrzymali` | stróże pozwolili wójtowi wynieść drużynę | `znowu-na-schodach` | `wojt-o-wezwaniu`: +2 |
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
| `wyznanie` | odpowiedź na dylemat 4: 1 wydana, 2 wybaczona, 3 niedopałek zabrany, 4 przyznała się dopiero pod murem | `wyznanie`, `wit` | Odźwierny, Mira, wójt, epilog |
| `niedopalek` | kto ma niedopałek: 1 Mira, 2 drużyna (Ilsa), 3 wójt, 4 zgaszony | `wyznanie`, `wojt-o-szufladzie`, `szuflada`, `torba-w-celi`, `wit` | Wit, Odźwierny (światło), wójt |
| `nadpalony` | poświecili niedopałkiem Odźwiernemu, więc jest krótszy | `odzwierny` | Wit, kto przychodzi na róg |
| `po-wyznaniu` | Mira powiedziała, co dalej; po wybaczeniu także o luźnej płycie | `mira-po-wyznaniu` | `plyta` |
| `cisza` | 1 sprzedana za świece, 2 odmówiona | `pierwsza-kaplica` | wójt, Ilsa, epilog, `wojt-o-szufladzie`: +2 |
| `urazony` | wójt się obraził i ma już tylko jedną świecę | `pierwsza-kaplica` | cena ciszy, Ilsa, `wojt-o-szufladzie`: −2 |
| `ucieta` | widzieli ucięty knot | `swiecznik` | rozmowa o gromnicy: +2 |
| `podejrzenie` | wiadomo, że gromnicę ktoś zgasił | świecznik, wójt, wyznanie | `wojt-o-gromnicy` |
| `wojt-przyznal` | wójt przyznał, że kazał ją zgasić | `wojt-o-gromnicy` | wyznanie, `wojt-o-szufladzie`: +2 |
| `wskazal` | przyparty wójt wskazał na Mirę (tylko gdy ona tu jest) | `wojt-o-gromnicy` | wstęp do wyznania |
| `wojt-powie` | 1 sam powie wsi, 2 zostaje między nimi | `wojt-o-gromnicy` | epilog |
| `wojt-wie` | wójt widział list pradziada | `wojt-o-liscie` | `wojt-o-wezwaniu`: +2 |
| `prycze` | policzyli prycze | `sypialnia` | wójt |
| `tropy` | ile tropów prawdy mają, 0-4 | kufer, zeznanie, kronika, rysunki | brama, Ilsa, Bran, Wit (drugi trop: +4), epilog, cel `pukanie` |
| `trop-list` | mają list wójta | `kufer` | wójt, Ilsa, Wit, zeznanie: +4, dyktando: +4 |
| `trop-zeznanie` | Odźwierny opowiedział o pukaniu | `odzwierny` | Ilsa, Wit, scena za bramą, dyktando: +2 |
| `trop-kronika` | mają kronikę: chleb dla czterdziestu jeden jeszcze trzy dni po śmierci | `kronika` | Ilsa, Wit, pieczęć: +2 |
| `trop-rysunki` | widzieli rysunki za szparą | `rysunki` | Ilsa, Maciej, Wit, dyktando: +4 |
| `imiona` | imiona zamurowanych: 1 z kroniki, 2 ze ściany albo od Macieja; spalenie kroniki zabiera tylko te pierwsze | `imiona-z-kroniki`, `rysunki`, `imiona-ze-sciany`, `maciej-o-grobach`, `imiona-przepadly` | Wit, epilog |
| `piosenka` | słyszeli, jak śpiewa, żeby nie słyszeć | `odzwierny` | zeznanie: śpiew do końca zamiast próby |
| `uslyszal` | powiedzieli mu prawdę, a on musi to policzyć | `odzwierny` | `odzwierny-mysli`, `po-nocy-prawdy` |
| `wojt-wezwany` | Odźwierny chce rozmawiać z wójtem | `odzwierny` | `odzwierny`: to samo słowo nie działa drugi raz, `wojt-o-wezwaniu` |
| `zakladniczka` | Mira obiecała wrócić do celi pierwsza | `odzwierny` | `mira-o-obietnicy`, epilog |
| `raport` | Odźwierny zameldował się już raz | `odzwierny` | jego powitanie |
| `przysiega` | przysięgli, że nie podejdą do muru: 1 na serio, 2 kłamiąc | `odzwierny` | Bran, Odźwierny, Wit, epilog |
| `szczera` | mówili to poważnie | `odzwierny` | Bran, `odzwierny-swiatlo`, zejścia pod mur, epilog |
| `zastaw` | Odźwierny wziął świecę albo ich imiona | `odzwierny` | Wit przy Nowej warcie |
| `przylapani` | złapał ich na kłamstwie | `odzwierny` | następna próba: −2, `odzwierny-mysli`, `po-nocy`, Wit: −2 |
| `odmowa` | odmówili przysięgi | `odzwierny` | `po-nocy`, `odzwierny-mysli`, Wit: +2 |
| `czeka` | Odźwierny odłożył sprawę do rana | `odzwierny`, zdejmuje `noc` | `odzwierny-mysli`, `po-nocy`, `po-nocy-prawdy` |
| `brama` | jak ją otwarto: 1 przysięga, 2 prawda albo odmowa, 3 słowo z dylematu 4, 4 siła, 5 śmierć Odźwiernego; 0 zamknięta albo ominięta | rozmowy i sceny bramy | Bran, Odźwierny |
| `odpukali` | odpukali zza bramy | `za-brama` | co słychać zza muru, gdy Wit pyta o imiona |
| `klotnia` | po pierwszej nocy: 1 nie wtrącali się, 2 racja Brana, 3 racja Ilsy | `klotnia` | Ilsa |
| `brama-brana` | co usłyszał Bran: 1 to nie twoja wina, 2 mogłeś otworzyć, 3 milczenie | `bran-o-bramie` | co Bran mówi Witowi |
| `pradziad` | 1 sprawdzą kronikę, 2 może ktoś kazał tak napisać | `ilsa-o-kronice` | co Ilsa mówi, siadając do dyktanda |
| `imiona-warty` | Ilsa obiecała zapisać imiona ośmiu | `bran-o-warcie` | Ilsa przy Wicie, epilog |
| `skryptorium` | 1 skryba zginął, 2 skończył dyktando, 3 dyktuje dalej bez kroniki | `skryba-ginie`, `dyktando` | epilog |
| `kronika` | 1 niosą ją i nikt nie zdecydował, 2 pokazana wsi, 3 schowana, 4 spalona | `kronika`, `ilsa-z-kronika` | wójt, Wit, epilog |
| `pieczec` | 1 zdjęta, 2 rozsypana, więc zostają drzwi | `pieczec` | `pieczec` |
| `maciej` | 1 wyprowadzony, 2 wyniósł drużynę po klęsce, 3 nie żyje, 4 wrócił sam po śladach | `maciej-wychodzi`, `kleska-z-maciejem`, `maciej-ginie`, `maciej-ginie-w-kaplicy`, `prog-wylom-maciej` | kaplica, wójt, epilog |
| `maciej-idzie` | Maciej jest w drużynie | `maciej`, `maciej-czeka`; zdejmują próg, klęska i mur | próg ossuarium, wyłom, klęska |
| `maciej-czeka` | kazali mu czekać | `maciej` | `maciej-czeka` |
| `szpara` | Maciej powiedział, co widział za szparą | `maciej` | `maciej` |
| `dobity` | dobili śpiącego | `dobity` | Maciej w kaplicy |
| `wylom` | Maciej powiedział o ruchomym kamieniu | `maciej-o-wylomie` | `wylom-od-macieja` |
| `szuflada` | wójt odmówił niedopałka | `wojt-o-szufladzie` | `wojt-o-szufladzie`: drugi raz się nie prosi |
| `wezwanie` | 1 wójt zejdzie, 2 odmówił, 3 powiedzą, że chory | `wojt-o-wezwaniu` | Wit, epilog |
| `wojt-przy-murze` | wójt zszedł | `wit` | Wit: +2, Nowa warta, epilog |
| `obietnica` | Mira: 1 zwolniona ze słowa, 2 wróci na jedną noc | `mira-o-obietnicy` | epilog |
| `zlamana` | zeszli pod mur mimo szczerej przysięgi | zejścia pod mur | Wit: −2, epilog |
| `wejscie` | którędy przyszli: 1 od bramy, 2 z boku, 3 od tyłu | zejścia pod mur | powitanie Wita |
| `wit-raz` | ile razy Wit już ich słuchał | `wit` | powitanie Wita |
| `zadal` | róg już zabrzmiał | `rog-ucichl`, `wit` | kto przychodzi, Wit |
| `zapalone` | światło już raz pokazano Witowi | `wit` | `wit`: drugi raz mówi krócej |
| `zbiorka` | Wit powiedział prawdę swoim ludziom | `wit` | `wit` |
| `warta` | kto wziął wartę: 1 Bran, 2 Ilsa, 3 Mira, 4 wójt | `wit`, `odzwierny-swiatlo` | epilog |
| `rog` | kto podniósł róg: 1 Bran, 2 Ilsa, 3 Mira | `kapitan-pada` | epilog |
| `mur-puszcza` | zegar się zapełnił i zaczął się finał bez rozmowy | `mur-puszcza` | mur, klęska |
| `mur-wygrany` | przy otwartym murze Wit padł przed drużyną | `mur-wygrany` | epilog |

**Osobne misje.** „Krypta stróżów” i „Relikwia pod ołtarzem” zostają jako krótkie scenariusze w nowym formacie, z tymi samymi mapami, imionami i tekstami.

## Cele kalibracji

Mierzy je symulacja botów na poziomie „Wyprawa”; człowiek zwykle radzi sobie lepiej.

- Każda symulacja kampanii kończy się zakończeniem. Zero zapętleń na 200 gier.
- Każde zakończenie i każda scena pojawia się w co najmniej jednej z 200 gier.
- Pojedyncze starcie bot wygrywa w 55-85% gier. Klęska prowadzi dalej, nigdy do ekranu końca.
- Żadna strategia (sam ogień, sam hałas, sama walka wręcz) nie wygrywa częściej niż zwykły bot o więcej niż 10 punktów.
- Do finału dochodzi się średnio po 1-2 noclegach.

Testy z ludźmi, których nie zastąpi symulacja, są w [MANUAL_CHECKS.md](MANUAL_CHECKS.md).
