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

**Miejsca i starcia**

| Miejsce | Pytanie taktyczne albo rola |
|---|---|
| Kaplica (bezpieczna) | nocleg, talenty, rozmowy przy świecy, wójt, pusty ołtarz |
| Kruchta, prolog | dwóch strażników w wąskim przejściu i rozlana oliwa: zwabić, podpalić czy obejść? |
| Sala stróżów | łucznik za skrzyniami trzyma korytarz pod ostrzałem: spalić osłonę, zgasić znicz czy obejść bokiem? |
| Skryptorium | mag podnosi poległych, dopóki palą się trzy znicze: kto gasi, a kto trzyma linię? |
| Ossuarium | wyprowadzić grabarza Macieja i nie obudzić śpiących |
| Mur, finał | kapitan osłania strażników, dopóki stoi przy murze: odciągnąć go czy dać mu powód, by odszedł? |

**Połączenia.** Kaplica ↔ kruchta → sala stróżów ↔ skryptorium i ossuarium. Do muru prowadzą trzy drogi: brama Odźwiernego w sali stróżów, pieczęć w skryptorium i szczelina w ossuarium.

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

**Osobne misje.** „Krypta stróżów” i „Relikwia pod ołtarzem” zostają jako krótkie scenariusze w nowym formacie, z tymi samymi mapami, imionami i tekstami.

## Cele kalibracji

Mierzy je symulacja botów na poziomie „Wyprawa”; człowiek zwykle radzi sobie lepiej.

- Każda symulacja kampanii kończy się zakończeniem. Zero zapętleń na 200 gier.
- Każde zakończenie i każda scena pojawia się w co najmniej jednej z 200 gier.
- Pojedyncze starcie bot wygrywa w 55-85% gier. Klęska prowadzi dalej, nigdy do ekranu końca.
- Żadna strategia (sam ogień, sam hałas, sama walka wręcz) nie wygrywa częściej niż zwykły bot o więcej niż 10 punktów.
- Do finału dochodzi się średnio po 1-2 noclegach.

Testy z ludźmi, których nie zastąpi symulacja, są w [MANUAL_CHECKS.md](MANUAL_CHECKS.md).
