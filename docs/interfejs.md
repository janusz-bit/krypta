# Interfejs

Scena 3D wypełnia ekran, a nad nią leży zwykły HTML i CSS, który składa Blood (`hud/`). Teksty dla gracza są po polsku i takie jak tutaj.
Wygląd zostaje z pierwszej wersji: krypta przy świecach, paleta i kroje Alegreya Sans, portrety we wnękach z łukiem, płomień nad tym, kto ma turę, ruch jako świeca, która się skraca.

## 1. Podstawy

- Barwy: `night #11181a`, `stone #1c2628`, `stone-high #273336`, `stone-lit #344346`, `seam #3b494b`, `bone #eadfc8`, `dust #a9a392`, `candle #e2a24c`, `candle-lit #efb364`, `verdigris #6fa796` (drużyna), `oxblood #b9523f` (wrogowie), `wound #f0b7a4`, `ink #241a0c`.
- Tekst 1,125rem, nigdy poniżej 1rem. Jeden promień 6 px. Marginesy 16 px. Ramki najwyżej dwie w głąb.
- Przyciski mają co najmniej 48 px wysokości. Na ekranie jest najwyżej jeden przycisk główny.
- Zmieniany HTML jest łatany, a nie wstawiany od nowa, żeby nie ginął fokus ani hover.

| Stan przycisku | Wygląd |
|---|---|
| spoczynek | tło `stone-high`, obwódka `seam` |
| hover (tylko mysz) | tło `stone-lit` |
| fokus | obwódka `candle` 2 px, odstęp 2 px |
| wciśnięty | przesunięty o 1 px w dół |
| wybrany | tło `bone`, tekst `night`, `aria-pressed` |
| niedostępny | obwódka przerywana, tekst `dust`, `aria-disabled`, nadal przyjmuje fokus; powód trafia do wiersza wskazówki |
| czeka na agenta | zamiast czynności jeden wiersz z wnęką i płomieniem; po 8 s przycisk `Przejmij` |

Powody: `Za daleko.` `Bran nie ma już akcji w tej turze.` `Brak komórek czaru.` `Teraz tura: Mira.` `Bran leży. Nikogo nie zostawicie.`
Czekanie: `Mira wybiera…` (gra nią agent), `Strażnicy wybierają…`. Pod imieniem bohatera agenta stoi słowo `agent`. W turze agenta znika karta próby, cele i wybrane narzędzie.

## 2. Stałe obszary

| Obszar | Od 860 px | Telefon |
|---|---|---|
| miejsce (lewy górny róg) | jeden wiersz do 420 px: `Kruchta · Znajdź przejście`, pod nim zegar `Mur pęka 1/3` | to samo, do 62% szerokości, wielokropek |
| narzędzia (prawy górny róg) | `Dziennik`, `Menu` | same ikony 48×48 z `aria-label` |
| wskazówka | jeden wiersz, wyśrodkowany nad paskiem | do dwóch wierszy |
| pasek (dół) | wyśrodkowany, do 1040 px | cała szerokość, w trzech rzędach |

- **Pasek:** wnęki drużyny (56×68 px, imię i `18/28`), iskry (płomień i liczba), świece (świeca i liczba), czynności (112×72 px, ikona nad napisem), na końcu przycisk główny.
- **Pasek na 390 px:** razem do 320 px. Wnęki z imieniem pod spodem i zapasy, czynności po cztery w rzędzie (56 px), przycisk główny w tej samej siatce.
- **Telefon poziomo (844×390):** pasek w jednym rzędzie, inicjatywa w górnym rzędzie między miejscem a narzędziami. Przy tekście 125% czynności stoją po cztery w dwóch rzędach.
- `Utracono połączenie. Łączę ponownie…` stoi ponad wszystkim, a okładki, arkusze i rozmowa zaczynają się pod nim. Powód odmowy na początku, w misjach i na końcu stoi u góry.
- Nic nie jest przyklejone nad treścią. Gdy przy dużym tekście coś się nie mieści, przewija się cały dół ekranu.
- **Dziennik:** arkusz na całą wysokość (420 px z prawej, na telefonie cały ekran) z zakładkami `Zdarzenia`, `Fakty`, `Zasady`. Nic nie przewija się w ramce wewnątrz strony.

## 3. Tryby

**Eksploracja.** W pierwszej sekundzie: gdzie jestem, idziemy razem, czego można dotknąć.
Czynności: `Razem` / `Osobno`, `Pochodnia`, `Rzuć kamyk`, `Postój` (z ceną: `spala świecę`). Bez przycisku głównego i bez paska inicjatywy. Klik w posadzkę to marsz, klik we wnękę albo w figurkę bohatera wybiera prowadzącego, klik w rzecz otwiera kartę próby z najwyżej trzema czasownikami.

**Walka.** W pierwszej sekundzie: czyja tura, co jeszcze może zrobić, kto następny.
Na górze pasek inicjatywy z wnękami 44 px. Wnęka drużyny ma łuk i pełny pasek PW, wnęka wroga płaski, wyszczerbiony szczyt i pasek w ukośne kreski. Wnęka działającego bohatera rośnie do 72 px i pokazuje `PW 18/28`, `KP 18` i świecę ruchu. Czynności: ataki, czar z komórkami (`2/3`), `Sprint`, `Odepchnij`, `Pomóż` albo `Podnieś`, `Kamyk`, czynność z talentu; główny przycisk `Zakończ turę`.
Spacja nie kończy tury. Gdy bohaterowi skończył się ruch, a ma jeszcze cios pod ręką, wskazówka mówi `Bran ma jeszcze atak.` Kto wyszedł schodami z walki, stoi przy innych we wnęce z podpisem `za progiem`. Leżący bohater: wnęka przechylona o 8° i słowo `leży`. W cudzej turze zamiast czynności stoi `Teraz tura: Strażnik.` Zapowiedziany cios ma na posadzce kreskowane pola i podpis, np. `Zimny krąg`.

**Rozmowa.** W pierwszej sekundzie: kto mówi, czego chce, co mogę odpowiedzieć.
Scena ciemnieje do 60%, kamera zwraca się na rozmówcę. Od 860 px kolumna 480 px z prawej, na telefonie arkusz na dolnych 60%; zawsze pod nazwą miejsca i narzędziami, także przy dużym tekście. Kolejno: wnęka 72 px i imię, kwestia (1,375rem), wtrącenia drużyny (wnęka 48 px i zdanie), do czterech numerowanych odpowiedzi po co najmniej 56 px. Odpowiedź z próbą ma po prawej `Ilsa · 55%`. Niedostępna jest widoczna z powodem. Odnośnik `Wcześniej` otwiera dziennik.

**Kaplica.** W pierwszej sekundzie: tu jest bezpiecznie, są trzy osoby i jedna droga w dół.
Trzy wysokie wnęki (280×420 px): portret, imię, wartość (`Przysięga`, `Prawda`, `Wolność`), PW, lista `Pamięta` i do dwóch przycisków, `Porozmawiaj: o …` i `Wybierz talent`. Pod nimi `Nocleg` z ceną `Rany znikną. Mur pęka: 1 z 3.` i główny `Zejdź niżej`. Na telefonie wnęki to wiersze po 96 px, które się rozwijają. Talent to arkusz z dwiema regułami po jednym zdaniu i `Wybierz`; `Zmień talent` jest tu darmowe. Po wyjściu z kaplicy (rozmowa, walka, inne miejsce) arkusz talentów i mapa zejścia zamykają się same.
Rzecz wskazana w scenie ma kartę także w kaplicy (wtedy `Zejdź niżej` nie jest główny), a rzeczy i obcy bez własnego przycisku są na liście celów.

**Mapa zejścia.** Pionowy przekrój krypty: kaplica na górze, niżej wnęki miejsc połączone schodami. Przy każdym słowami to, co wiadomo: `ciemno · śpi: 2, czuwa: 1`, a gdy drużyna nikogo tam nie zna, sama jasność; miejsce, w którym nie była, ma napis `nieznane`. Miejsce bez powrotu mówi o tym nad przyciskiem. Dane daje `View.stops`.

**Początek.** Napis `Krypta` w lewym dolnym rogu, pod nim `Kontynuuj` (główny; widać go, gdy jest gra, do której da się wrócić, a skończona się nie liczy), `Nowa gra` (główna bez `Kontynuuj`), `Misje`, `Ustawienia`, `Źródła`. Bez hasła. Za menu widać miejsce trwającej gry, a gdy jej nie ma, pustą kaplicę. Bez połączenia `Kontynuuj`, `Nowa gra`, misje i `Zagraj inaczej` są niedostępne z powodem `Utracono połączenie. Łączę ponownie…`.

**Koniec.** Tytuł i 3-5 zdań z faktów, każde przy wnęce osoby, której dotyczy. `Zagraj inaczej`, `Źródła` i `Wyjdź do początku`. Bez punktów. Arkusze stołu zamykają się same, a gdy nowa gra ruszy gdzie indziej (druga karta, po zerwaniu), stół pokazuje ją od razu.

## 4. Karta próby

Jeden wzór dla ciosu, zamka i perswazji.

1. **Kto i co:** `Mira otwiera zamek`. Pod spodem wnęki 44 px z szansami (`Mira 65% · Ilsa 40%`); wybór zmienia osobę. W walce tylko działający bohater.
2. **Szansa:** `65%` (2rem), obok `potrzeba 8 na k20`.
3. **Pasek wyniku** 12 px: kreskowany `nie uda się`, kropkowany `uda się z kosztem`, pełny `uda się`. Przy ciosie `pudło`, `trafienie`, `trafienie krytyczne`.
4. **Okoliczności**, najwyżej cztery: `▲ osaczony +2`, `▼ ciemno −4`, `Bran nie pomaga: złamane słowo`.
5. **Stawka:** rodzaj skutku, nie treść: `Z kosztem: zamek zgrzytnie.` `Z kosztem: 1k4 obrażeń.` `Usłyszy: Strażnik, Łucznik.` (tylko ci, których widać) `Zapali się też: Skrzynie.` Przy ciosie `ok. 7 obrażeń`.
6. **Iskra:** przełącznik `Użyj iskry (masz 2)`; po włączeniu `Dwa rzuty, liczy się lepszy: 88%`. Stoi obok przycisku głównego.
7. **`Rzuć`**, przy ciosie `Uderz`.

**Napisy czynności** mają dwukropek i nazwę bez odmiany: `Otwórz: Krata`, `Otwórz zamek: Krata`, `Wyważ: Krata`, `Podpal: Oliwa`, `Przejdź: Schody`, `Odepchnij: Szkielet`. Czynność bez próby (szansa 100) nie ma kości ani przełącznika iskry, tylko stawkę.

Od 860 px karta ma 340 px szerokości i stoi z prawej nad paskiem, nigdy na celu: gdy ten jest pod nią, karta staje z lewej. Na telefonie to arkusz w miejscu paska, a kamera odsuwa cel nad niego: cios ma do 280 px, próba z wyborem osoby i ostrzeżeniami do 460 px. W rozmowie karta stoi obok niej od 1024 px, a niżej ją zastępuje i pokazuje wtedy całą wybraną odpowiedź.
Bez iskier przełącznika nie ma.

Czynność bez próby ma na karcie przycisk nazwany czasownikiem, np. `Zgaś`, `Podpal`, `Przejdź`.

**Najpierw spojrzenie, potem decyzja.** Mysz: hover pokazuje kartę i `65%` nad celem, klik rzuca. Dotyk: pierwsze dotknięcie otwiera kartę, drugie w ten sam cel albo `Rzuć` zatwierdza, dotknięcie obok anuluje. Dotknięcie posadzki przy otwartej karcie tylko ją zamyka, bo marsz robi hałas; dopiero następne prowadzi. Mysz prowadzi od razu, a po wyniku rzutu dotyk też. Klawiatura: Tab po celach od najbliższego, Enter rzuca, `I` przełącza iskrę, Esc anuluje. Karta otwarta przyciskiem (lista celów, odpowiedź) przenosi fokus na `Rzuć`, a zamknięta oddaje go temu przyciskowi.

- **Cel bez wybranego narzędzia.** Wróg: pierwszy dostępny atak. Leżący albo towarzysz obok w walce: pomoc. Rzecz: karta z pierwszym dostępnym czasownikiem, u tego, kto zrobi to najlepiej. Obcy z tematem: rozmowa. Figurka bohatera poza walką: prowadzący. Po oliwie bez ognia i przez otwarte drzwi po prostu się idzie.
- **Mysz a karta.** Przejazd po posadzce nie zamyka karty, a inny cel ją podmienia. Gdy gracz coś na karcie wybrał (chętnego, czasownik, iskrę), mysz jej nie rusza. Wynik rzutu znika dopiero nad innym celem, a po zmianie tury razem z nią; wynik, który właśnie zaczął walkę (zasadzka), zostaje.
- **Po cudzym ruchu** karta zostaje, jeśli czynność nadal jest dozwolona, ale klik i dotknięcie celu znowu tylko pokazują, także po drgnięciu myszy nad nim; `Rzuć` działa od razu. Cel, którego już nie ma albo który stał się niedostępny, zabiera kartę; narzędzie zostaje, jeśli nadal działa. Droga i obszar czaru gasną.
- **Podejdź i zrób.** Gdy czynność wymaga innego pola, bohater najpierw idzie (poza walką i razem: marszem), a potem robi ją sam, jeśli nadal jest dozwolona z tą samą albo lepszą szansą; gorsza tylko otwiera kartę, tak samo jak iskra, której już nie ma (karta bez iskry). Przerywa to nowy wróg, rozmowa, walka, cudza tura, utracony cel, klawisz albo klik gracza i zerwane połączenie.
- **Prośba w drodze** blokuje następną, a karta pokazuje toczącą się kość. Po zerwaniu połączenia czeka; nowy pełny stan ją zamyka i nic nie rusza samo.

**Wynik:** ścianka k20 przez 600 ms, suma i próg (`19 na próg 14`), słowo wyniku (`nie udało się`, `udało się z kosztem`, `udało się`; przy ciosie `pudło`, `trafienie`, `trafienie krytyczne`), jedno zdanie skutku. Nazwa celu pochodzi sprzed rzutu, bo pokonanego nie ma już w widoku. Ten sam wiersz z okolicznościami trafia do dziennika. Gdy po rzucie zaczyna się rozmowa, wynik jej nie zasłania: na wąskim ekranie stoi nad nią, a szerzej i na telefonie poziomo obok. Na telefonie poziomo odpowiedzi stoją z prawej strony kwestii, więc widać je bez przewijania. Pytanie o rzut nadal zajmuje na wąskim ekranie jej miejsce.

## 5. Zasady świata na ekranie

| Zasada | Co widać |
|---|---|
| światło | przy bohaterze płomień i `w świetle` albo kaptur i `w cieniu`; pochodnia rysuje krąg na posadzce |
| hałas | krąg, dokąd słychać drużynę: szeroki razem, wąski osobno (`Game.step_noise`); wróg, który usłyszy (`Game.hearers`), ma podpis `usłyszy` |
| wrogowie | znak i słowo: zamknięte oko `śpi`, otwarte `czuwa`, ucho `nasłuchuje` |
| ogień | gdy ktoś trzyma albo celuje ogniem, palne rzeczy (`flammable`) mają obrys i `zapali się`; płonące pola (`fires`) są kreskowane |

Nie ma osobnych liczników. Te same słowa są w karcie próby.

**Nad figurkami** stoją imię, PW i stan słowem. Napisy nie nachodzą na siebie ani na interfejs; gdy brakuje miejsca, ustępują najpierw rzeczy, potem postronni, a na końcu cel i działający. Zapowiedź niewidzianego sprawcy ma podpis nad środkiem swoich pól. Liczby na chwilę: `7`, krytyczne `12!`, `pudło`, `+5` przy leczeniu, `+4` przy pomocy, a przy talencie jego nazwa. Przy cudzej próbie słowo wyniku. Przy mniejszym ruchu liczby nie unoszą się, tylko gasną.

## 6. Spór wartości

- **Przed wyborem:** pod odpowiedzią wnęka 32 px i słowo, np. `Bran · przysięga`. Mówi, czyja to sprawa, nie co ta osoba pomyśli. Bez plusów, minusów i barw. Każda taka osoba mówi nad odpowiedziami jedno zdanie: `Dałem mu słowo.`
- **Po wyborze:** jedno zdanie reakcji i przez 4 s `Bran to zapamięta.`
- **W kaplicy:** `Pamięta` z najwyżej trzema zdaniami. Nigdzie nie ma liczby ani paska.

## 7. Pierwsze dziesięć minut

Jedna wskazówka naraz. Znika, gdy gracz to zrobi, i nie wraca też w następnej grze. Wszystkie można przeczytać w `Dziennik → Zasady`. Po dotknięciu `Kliknij` zmienia się w `Dotknij`. Gdy pasuje kilka, wygrywa wcześniejsza z listy. Na karcie próby stoją tylko te o próbie, w kaplicy tylko ta o kaplicy (rozmowa przy świecy ma próby, więc mówi też o iskrze).

| Wskazówka | Pojawia się | Znika, gdy gracz |
|---|---|---|
| `Kliknij posadzkę, żeby iść.` | eksploracja, da się maszerować | przejdzie choć raz |
| `Kliknij kratę. Najpierw szansa, potem rzut.` | widać zamknięte na zamek drzwi | otworzy kartę próby przy rzeczy |
| `Kliknij wnękę, żeby spróbował ktoś inny.` | próba się nie udała, a może ją podjąć inny bohater | zmieni chętnego albo prowadzącego |
| `W ciemności trudniej trafić i łatwiej się ukryć.` | ciemne miejsce, jest `Pochodnia` | zapali albo zgasi pochodnię |
| `Krąg pokazuje, dokąd was słychać.` | widać śpiącego wroga | wybierze `Razem` albo `Osobno` |
| `Płomień wskazuje, czyja tura.` | tura bohatera gracza | zrobi cokolwiek w walce |
| `Świeca to ruch. Każde pole ją skraca.` | po ruchu w tej turze | zakończy turę albo zrobi coś, gdy ją widzi |
| `Drewno i oliwa zajmą się od ognia.` | widać oliwę albo skrzynie | gdzieś zapali się ogień |
| `Wnęka pod odpowiedzią: ta osoba ma w tym swoją sprawę.` | rozmowa ze sprawą kogoś z drużyny | odpowie |
| `Iskra: dwa rzuty, liczy się lepszy.` | karta z rzutem, drużyna ma iskrę | włączy iskrę |
| `Dwoje przy jednym wrogu trafia łatwiej.` | walka, w drużynie jest łotrzyk | zaatakuje wroga w walce |
| `W kaplicy nic wam nie grozi.` | bezpieczne miejsce | zrobi tam cokolwiek albo otworzy talent |

W wierszu stoi najwyżej jedna rzecz: najpierw świeży powód albo `Bran to zapamięta.` (4 s), potem `Bran ma jeszcze atak.`, na końcu wskazówka.

## 8. Sterowanie

Klik albo dotyk: patrz karta próby. Poza walką dotknięcie posadzki od razu prowadzi (przy otwartej karcie próby najpierw ją zamyka). Zmiana prowadzącego odkłada narzędzie i gasi drogę. Przeciąganie obraca kamerę, prawy przycisk albo dwa palce przesuwają, kółko i szczypanie przybliżają. `WASD` przesuwa, `Q`/`E` obraca, próg 8 px odróżnia klik od przeciągnięcia.

- Strzałki przesuwają kursor po polach, od pola prowadzącego albo tego, czyja tura, i od razu pokazują to, co mysz. `Enter` to klik w to pole. Strzałka przenosi fokus na planszę (rozdz. 9).
- `1`-`9` to kolejne przyciski paska bez `Zakończ turę` (w eksploracji `1` i `2` to `Razem` i `Osobno`), a w rozmowie kolejne odpowiedzi. `I` przełącza iskrę. `Tab` idzie po celach.
- `Esc` cofa po jednym: karta, narzędzie, kursor, arkusz, a na końcu otwiera menu.
- Arkusz zasłania scenę i pasek: ich przyciski pod nim nie działają, a klik albo dotknięcie sceny tylko go zamyka.
- `Spacja` nic nie robi. `Enter` na przycisku z fokusem naciska ten przycisk, a w polu tekstowym klawisze należą do niego. Przytrzymany klawisz powtarza tylko strzałki.

## 9. Dostępność

- Kolejność fokusu: miejsce, narzędzia, inicjatywa, plansza, lista celów, karta próby, pasek. Lista celów to ukryte wizualnie prawdziwe przyciski, np. `Szkielet łucznik, 6 pól, 65%`. Arkusze trzymają fokus i oddają go temu, co je otworzyło. Gdy przycisk z fokusem znika, fokus zostaje w tym samym obszarze (na karcie próby na niej samej), a z pustego schodzi na pasek. Płótno ma `aria-hidden`.
- **`Plansza`** to osobne miejsce fokusu (`role="application"`, opis `Strzałki wybierają pole, Enter idzie albo działa.`). Prowadzi do niego `Tab` i każda strzałka naciśnięta poza kartą, arkuszem i rozmową, więc następny `Enter` dotyczy pola, a nie przycisku, na którym fokus stał wcześniej. Na karcie strzałki ją przewijają. Czytnik słyszy pole: jak daleko leży od działającego, co na nim jest i co zrobi `Enter`, np. `3 w prawo, 1 w górę. Krata. Enter: Otwórz zamek: Krata, 80%.`, a gdy nic, to powód z rdzenia. Mysz i dotyk tego nie mówią.
- Dziennik to `role="log"`, wskazówka i zmiana tury `role="status"`. Pilny jest tylko komunikat `Utracono połączenie. Łączę ponownie…`.
- `prefers-reduced-motion` i `Mniej ruchu`: kamera przeskakuje, płomienie stoją, kość nie wiruje.
- Skala tekstu 100, 125 i 150%. Strona pozwala na przybliżanie. Przy 150% nic nie jest ucięte.
- Strona, wynik, stan wroga i światło mają zawsze kształt albo słowo oprócz barwy.
- `Dostępność`: rozmiar tekstu, mniej ruchu, wysoki kontrast, `Dymki czekają na kliknięcie`, tempo animacji 1× lub 2×, głośność.
- `Wyzwanie` stoi osobno: `Opowieść` (wrogowie popełniają błędy, dwie iskry więcej), `Wyprawa`, `Próba` (wrogowie współpracują, nocleg leczy jedną ranę).
- `Stół`: każdy bohater ma przełącznik `Ty` / `Agent`, a wrogowie `Agent` / `Bot`; człowiek nimi nie gra. Sekcja jest tylko przy stole w trwającej grze z serwerem.

## 10. Pozostałe napisy

- **Stół:** `Runda 2`, `rany: 1`, `Kość się toczy.` (dla czytnika), `Dalej` na dymku, który czeka na kliknięcie.
- **Karta próby:** `Bran atakuje`, `odpycha`, `pomaga`, `otwiera zamek`, `odpowiada`, a przy talencie jego nazwa.
- **Mapa zejścia:** `Zejdź`, `tu jesteście`, `Stąd nie ma powrotu.`
- **Arkusze:** `Wróć`, `Zamknij`, `Wyjdź do początku`, `zrobione` przy spełnionym celu, `Bran pamięta`.
- **Ustawienia:** `Rozmiar tekstu`, `Tempo animacji`, `Głośność`, `Wrogowie`.
- **Wczytywanie:** `Wczytuję grę…`, `Siadam do stołu…`, a po błędzie `Spróbuj ponownie` i jedno zdanie: `Ta przeglądarka nie obsługuje WebGL2, a bez niego nie da się narysować krypty.`, `Nie udało się wczytać gry. Sprawdź połączenie i spróbuj ponownie.` albo `Gra się zatrzymała. Po ponownym wczytaniu wrócisz do ostatniego ruchu.`
- **Plansza dla czytnika:** `To samo pole`, `2 w lewo, 1 w dół`, `Enter: idź tutaj.`, `Enter: rzuć kamyk.`, `Enter: prowadzi Ilsa.`, a przy celu jego nazwa z listy celów.
- **Bez serwera:** `Nie udało się wczytać misji.`

## 11. Kontrola przed oddaniem

Zrzuty przy szerokości 1440, 1024, 768 i 390 px, telefon poziomo (844×390) i tekst 150%. Nic się nie nakłada, nie ucina i nie przewija w bok. Kontrast tekstu co najmniej 4,5:1, także po najechaniu myszą na wybrany przycisk. Cała pierwsza walka i jedna rozmowa samą klawiaturą.

Ekrany bez gry: `blood run krypta.hud.preview.main -- KATALOG`, a potem `python3 -m http.server` w tym katalogu. Sama scena: komentarz na górze `web/podglad/scena.html`.
