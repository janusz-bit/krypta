# Do zrobienia

Przepisanie Krypty z Rust i Bevy na Blood jako małego drużynowego RPG. Pozycje z `## Backlog` wykonuje cykliczny `$todo-orchestrator`, aż lista będzie pusta.
Dokumenty z `docs/` są specyfikacją: pozycja mówi, co i w jakim zakresie, a szczegóły są tam.

## Rules for AI agents

- **Tryb:** równoległy, `maxConcurrent = 3`, pełny backlog. Wykonawca **nie edytuje** `TODO.md` ani `docs/MANUAL_CHECKS.md`. W opisie PR-a pisze `Implements TODO: <dokładny tytuł>`.
- **Kolejność:** od góry. Pozycja z `**Requires:**` czeka, aż wymienione pozycje będą scalone. Równolegle idą tylko pozycje o rozłącznym `**Scope:**`.
- **Nowe wpisy w trakcie:** tylko potwierdzone w kodzie usterki **P0/P1** (awaria, utrata danych, rozjazd stanu, bezpieczeństwo, zepsute budowanie albo CI), ze `**Scope:**`, `plik:wiersz`, warunkiem ukończenia i testem. Bez upiększeń, refaktorów i pomysłów na przyszłość. Najpierw sprawdź, czy wpis już jest.
- **Decyzje:** przeczytaj `docs/DECISIONS.md`. Nie wracaj do porzuconych kierunków.
- **Tylko praca dla agenta:** urządzenia, ludzie i ocena słuchem trafiają do `docs/MANUAL_CHECKS.md`.
- **Zrobione** znaczy: bramka `blood check && blood lint && blood test` przechodzi lokalnie i w CI, recenzja innej rodziny modeli nie ma otwartych uwag P0/P1, PR jest scalony.
- **`**Model:**`** to zalecenie z `model-routing`. Gdy limit się skończy, użyj zastępcy z tej matrycy.

## Backlog

- **Rdzeń: silnik, wzrok i walka w jednym miejscu** *(orkiestrator, 2026-12-25)*
  - **Scope:** `core/engine.blood`, nowe `core/{sight,path,battle,bot,legal,sheet}.blood`, puste gniazda `core/{field,things,story,camp,director,text}.blood`, testy obok. Typy kontraktu tylko, gdy to konieczne.
  - **Requires:** –
  - **Problem:** `core/` ma typy, katalog i silnik rzutu, ale nie ma rozgrywki. Zachowanie starej wersji opisują `crates/core/src/{game,bot,view}.rs`.
  - **Done when:** `Game.new` i `Game.apply` prowadzą jedno miejsce od pierwszego kroku do końca walki według `docs/zasady.md` 1, 2, 5 (tylko `move`), 6 (bez talentów) i 11 (bot wrogów); `Game.legal`, `Game.path` i `Game.view` zwracają rachunek, który dokładnie zgadza się z rzutami; `Game.new` zamienia znaki mapy na rzeczy. Gniazda mają sygnatury z `docs/architektura.md`, a silnik woła je we właściwej kolejności, żeby następne pozycje zmieniały tylko swoje pliki. Kontrakty z rozdz. 12 zasad obowiązują.
  - **Tests:** testy przez `Game.apply` dla każdej okoliczności ciosu, okazyjnego ataku, pomocy, odpychania, zapowiedzi i jej przerwania, powalenia i przybysza w trakcie tury; własność „odrzucona komenda nie zmienia skrótu” na losowych komendach; 200 losowych walk bez pułapki; każdy z błędów 1-7 z `docs/parytet.md` ma test.
  - **Model:** `claudeAgent/claude-opus-5-6` (effort high); recenzja `antigravity/gemini-4-neon` (high).

- **Modele: format i przygotowanie zasobów w Blood** *(orkiestrator, 2026-12-25)*
  - **Scope:** `models/`, `tools/*.blood`, `tools/package.blood`, nowe pliki w `assets/models/` i `assets/ui/`, `assets/ZRODLA.md`, wpis w `workspace.blood`. Istniejących plików w `assets/` i `tools/*.mjs` nie ruszaj: używa ich stara gra.
  - **Requires:** –
  - **Problem:** modele przygotowuje skrypt Node (`tools/assets.mjs`) do plików GLB z PNG w środku (4,1 MB), które umie czytać tylko Bevy. Brakuje modeli Miry, wieśniaka, drzwi, znicza, skrzyni, grobowca, dźwigni, ołtarza, inskrypcji, schodów i pajęczyny.
  - **Done when:** `krypta.models` definiuje format przez `@derive(bind.Pack)`: siatki, szkielet z najwyżej 4 kośćmi na wierzchołek, skrócone klipy, osobne tekstury PNG. Program `krypta.tools.assets KATALOG` czyta repozytoria KayKit (CC0, wskaż dokładne) i zapisuje wszystkie istoty z `Kind`, klipy `idle run melee shoot cast hit death spawn`, planszę ze ścianami uciętymi na 1,25 i rzeczy z `PropKind`. Portrety Miry i wieśniaka w stylu obecnych, ikony nowych czynności z game-icons (autor i licencja w `ZRODLA.md`). Pierwsza scena do 2,5 MB. Uruchomienie dwa razy daje te same bajty.
  - **Tests:** odczyt i zapis formatu; próbka każdej figurki: liczba kości, suma wag 1, nazwy i długości klipów; test na małym GLB zapisanym w teście, bez sieci. W PR-ze zestawienie rozmiarów i zrzut kontrolny każdej figurki w pozie z klipu.
  - **Model:** `antigravity/gemini-4-neon` (high); recenzja `claudeAgent/claude-sonnet-5-6` (high).

- **Interfejs: ekrany, karta próby i styl** *(orkiestrator, 2026-12-25)*
  - **Scope:** `hud/`, `desk/package.blood`, `desk/state.blood` (same typy stanu ekranu), `web/index.html`, `web/style.css`, `web/podglad/`, wpisy w `workspace.blood`.
  - **Requires:** –
  - **Problem:** stary pasek jest rysowany na płótnie i nie zna eksploracji, rozmów, kaplicy ani prób. Widok (`core/view.blood`) jest gotowy.
  - **Done when:** `krypta.hud` zamienia `View`, `Legal` i stan ekranu na HTML wszystkich trybów z `docs/interfejs.md` 1-6: miejsce, narzędzia, pasek, inicjatywa, karta próby, rozmowa, kaplica, mapa zejścia, dziennik, początek, koniec, ustawienia, źródła. Styl z rozdz. 1, stałe `id`, `data-do`, etykiety nad figurkami. Ekran wczytywania z postępem i błędem (P17). Strona `web/podglad/` pokazuje każdy ekran z danymi z Blood, bez serwera i bez sceny 3D.
  - **Tests:** HTML z przykładowych widoków: każdy stan przycisku, powód przy niedostępnych, brak kierunku przy `stakes`, ucieczka znaków w tekstach ze scenariusza; brak powtórzonych `id`. Zrzuty wszystkich ekranów przy 1440, 1024, 768 i 390 px oraz przy tekście 150%.
  - **Model:** `claudeAgent/claude-fable-5-2` (effort medium); recenzja `antigravity/gemini-4-neon` (high).

- **Rdzeń: marsz, hałas, ogień i rzeczy** *(orkiestrator, 2026-12-25)*
  - **Scope:** `core/field.blood`, `core/things.blood`, testy obok; w `core/legal.blood` tylko czynności na rzeczach.
  - **Requires:** Rdzeń: silnik, wzrok i walka w jednym miejscu
  - **Problem:** świat nie reaguje: brak marszu drużyny, nasłuchujących, ognia, zamków, zniczy i schodów.
  - **Done when:** działa `docs/zasady.md` 2 (rzeczy ukryte), 3, 4, 5 i odwrót z 6, z podpowiedzią rachunku i ostrzeżeń o hałasie i ogniu w `Legal`. Schody zapamiętują stan miejsca i przywracają go po powrocie.
  - **Tests:** sala prób z wrogiem, drzwiami, oliwą, skrzyniami i zniczem ma co najmniej trzy różne wyjścia, każde zagrane komendami; ogień rozchodzi się tak samo przy każdym uruchomieniu; siły hałasu z tabeli; próba zamka z sukcesem, kosztem i porażką; powrót do miejsca zastaje je bez zmian.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Rdzeń: opowieść, rozmowy, cele i klęska** *(orkiestrator, 2026-12-25)*
  - **Scope:** `core/story.blood`, `core/camp.blood`, `core/director.blood`, testy obok; w `core/sheet.blood` tylko `TalkView`, cele, zegary i zakończenie.
  - **Requires:** Rdzeń: silnik, wzrok i walka w jednym miejscu
  - **Problem:** schemat scen, warunków i skutków jest gotowy, ale nic go nie wykonuje.
  - **Done when:** działa `docs/zasady.md` 1 (pomoc w próbie, iskra za porażkę), 7, 9, 10 i klęska z 6. Rozmowa trzyma stan w `Talk`, więc odświeżona karta pokazuje to samo. Skutki `ignite`, `noise`, `light`, `open` wołają gniazda z `things` i `field`.
  - **Tests:** każdy warunek i każdy skutek przez małe scenariusze; sukces, koszt i porażka tej samej odpowiedzi; wspomnienia zapisane mimo porażki; scena jednorazowa nie wraca nawet przy zagnieżdżeniu; cel dodający następny cel; granice mistrza gry z cofnięciem całej komendy; klęska z bezpiecznym miejscem i bez niego.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Scena 3D: plansza, światło i figurki w WebGL2** *(orkiestrator, 2026-12-25)*
  - **Scope:** `stage/`, `web/host.js`, `web/podglad/scena.html`, wpis w `workspace.blood`.
  - **Requires:** Modele: format i przygotowanie zasobów w Blood
  - **Problem:** obraz robił Bevy. Potrzebna jest własna scena w Blood z cienkim pośrednikiem JS.
  - **Done when:** `krypta.stage` według `docs/architektura.md` rysuje planszę i rzeczy (kopie w grupach), mgłę i światło z płynnym przejściem, cień od światła głównego, do 6 świateł punktowych, ogień, figurki ze szkieletem i przejściem 120 ms między klipami, podstawki, obszary z jednym obrysem (P19), krąg hałasu, pociski i falę czaru (P21), kamerę z P18, pole pod kursorem i położenie punktu na ekranie. Obraz jest nie gorszy niż `docs/walka.png`. Utrata kontekstu WebGL odtwarza scenę.
  - **Tests:** warstwa zapisująca wywołania GPU: liczba rysowań, brak alokacji na klatkę po rozgrzewce; macierze i wybór pola na znanych punktach; zrzuty planszy ze wszystkimi rzeczami i figurkami obok `docs/walka.png`; pomiar czasu klatki.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-helium` (high).

- **Serwer: strona, wypychanie zmian i MCP przy jednym stole** *(orkiestrator, 2026-12-25)*
  - **Scope:** `server/`, wpis w `workspace.blood`, `package.lock`.
  - **Requires:** Rdzeń: silnik, wzrok i walka w jednym miejscu
  - **Problem:** wspólny stół i narzędzia agenta istnieją tylko w `crates/server`.
  - **Done when:** `krypta.server` spełnia P9-P14 i protokół z `docs/architektura.md`, używa stosu z rozdz. „Serwer i agent” (wzorce w `~/.cache/krypta-blood-wzorce/`), ma narzędzia z P13 z opisami i schematami wejścia po polsku, zapisuje rozgrywkę na dysk i wraca do niej po restarcie, trzyma limity z błędu 11 i sprawdza cały `Origin` i `Host`. `wait_for_change` nie blokuje innych żądań, a odpowiedź dla agenta opisuje dokładnie jego komendę. Błędy 10-14 z `docs/parytet.md` mają testy.
  - **Tests:** warstwy w pamięci: dołączenie w trakcie gry, wolny klient, dwa żądania naraz, zły `Origin`, za duża wiadomość, restart; skrypt klienta MCP przechodzi pełną turę na prawdziwym gnieździe.
  - **Model:** `claudeAgent/claude-sonnet-5-6` (high); recenzja bezpieczeństwa `antigravity/gemini-4-neon` (high).

- **Dźwięk: efekty i tło z syntezy** *(orkiestrator, 2026-12-25)*
  - **Scope:** `sound/`, wpis w `workspace.blood`.
  - **Requires:** –
  - **Problem:** gra jest niema, a przepis dla małej gry wymaga mocnego dźwięku.
  - **Done when:** `krypta.sound` tworzy próbki w czystym Blood z ziarna: krok (kamień, gruz), cios, pudło, trafienie krytyczne, strzał, pocisk ognia, Roztrzaskanie, odepchnięcie, zamek, drzwi, zapalenie i zgaszenie, ogień w pętli, upadek, wstanie, kość, iskra, `Bran to zapamięta`, przycisk, zwycięstwo, klęska oraz trzy pętle tła: kaplica, krypta, walka. Każda próbka ma równą głośność, bez trzasków na końcach pętli. Wszystkie razem powstają w WASM poniżej 1,5 s albo na żądanie.
  - **Tests:** powtarzalność z ziarna, szczyt i głośność w zakresie, ciągłość pętli; program zapisujący WAV do odsłuchu.
  - **Model:** `antigravity/gemini-helium` (high); recenzja `claudeAgent/claude-sonnet-5-6` (medium).

- **Rdzeń: talenty** *(orkiestrator, 2026-12-25)*
  - **Scope:** `core/talents.blood`, punkty zaczepienia w `core/{battle,field,things,camp,legal}.blood`, testy obok.
  - **Requires:** Rdzeń: marsz, hałas, ogień i rzeczy; Rdzeń: opowieść, rozmowy, cele i klęska
  - **Problem:** 12 talentów ma opis (`core/talents.blood`), ale żaden nie działa.
  - **Done when:** każdy talent robi dokładnie to, co mówi jego jedno zdanie; `learn` działa tylko w bezpiecznym miejscu i od progu; `Legal` pokazuje czynności z talentów z rachunkiem.
  - **Tests:** dla każdego talentu ta sama sytuacja z nim i bez niego, z różnym wynikiem; Zasłona, Szarża i Linka współdziałają z ogniem i okazyjnym atakiem.
  - **Model:** `claudeAgent/claude-sonnet-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Rdzeń: opis dla agentów, kontrola i symulacja scenariuszy** *(orkiestrator, 2026-12-25)*
  - **Scope:** `core/{text,review,sim}.blood`, drużyna w `core/bot.blood`, `tools/scenario.blood`, testy obok.
  - **Requires:** Rdzeń: marsz, hałas, ogień i rzeczy; Rdzeń: opowieść, rozmowy, cele i klęska
  - **Problem:** autor scenariusza, człowiek albo agent, nie wie, czy jego opowieść da się przejść.
  - **Done when:** `Game.describe` i `summarize` spełniają P5-P7; `review` spełnia P3 i sprawdza też sceny, węzły bez wyjścia, próby bez `fail`, nieznane identyfikatory i nieosiągalne pola; bot drużyny gra według `docs/zasady.md` 11, bez wiedzy spoza widoku; `simulate` zwraca zakończenia, wynik każdego starcia, noclegi, sceny i odpowiedzi, których nikt nie zobaczył, oraz zapętlenia z ziarnem do odtworzenia. `krypta.tools.scenario PLIK` drukuje raport.
  - **Tests:** scenariusze z jednym celowym błędem każdy; misja nie do wygrania i misja ze ślepym zaułkiem są odrzucone; ten sam raport z tego samego ziarna; 200 gier małej misji poniżej 5 s z `--release`.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Stół gracza: wejście, karta próby i wskazówki** *(orkiestrator, 2026-12-25)*
  - **Scope:** `desk/`, testy obok.
  - **Requires:** Interfejs: ekrany, karta próby i styl; Rdzeń: marsz, hałas, ogień i rzeczy; Rdzeń: opowieść, rozmowy, cele i klęska
  - **Problem:** nie ma logiki między kliknięciem a komendą.
  - **Done when:** maszyna stanów z `docs/interfejs.md` 3, 4, 7 i 8: mysz, dotyk na dwa dotknięcia, klawiatura z kursorem pola, prowadzący, razem i osobno, podejdź i zrób (P8), iskra, powody, wskazówki pierwszych dziesięciu minut, ustawienia, czekanie na agenta. Błędy 15, 17, 18, 22 i 23 z `docs/parytet.md` są niemożliwe.
  - **Tests:** ciągi wejścia → komenda i stan karty dla każdego trybu; ruch agenta w trakcie celowania; zerwane połączenie z komendą w drodze; cała walka klawiaturą.
  - **Model:** `claudeAgent/claude-sonnet-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Klient WASM: odtwarzanie zdarzeń, połączenie i gra lokalna** *(orkiestrator, 2026-12-25)*
  - **Scope:** `client/`, `web/host.js`, `web/index.html`, `build-gry.sh`, `testy/`, wpis w `workspace.blood`.
  - **Requires:** Scena 3D: plansza, światło i figurki w WebGL2; Serwer: strona, wypychanie zmian i MCP przy jednym stole; Stół gracza: wejście, karta próby i wskazówki; Dźwięk: efekty i tło z syntezy
  - **Problem:** części nie tworzą jeszcze gry.
  - **Done when:** `./build-gry.sh` składa `dist/`, które działa z serwerem i bez niego, w podkatalogu i po odświeżeniu (zapis lokalny). P15, P16, P20 i P22 spełnione, budżety z `docs/architektura.md` dotrzymane.
  - **Tests:** zgodność skrótu natywnie i w WASM na 50 nagranych rozgrywkach; Chromium bez okna wczytuje grę, wygrywa krótką misję, przeżywa zerwanie połączenia i restart serwera, nie ma błędów w konsoli; zrzuty przy czterech szerokościach. Testy działają w CI.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Scenariusze: kaplica, kruchta, sala stróżów i krótkie misje** *(orkiestrator, 2026-12-25)*
  - **Scope:** `scenarios/`, `scenarios/*_tests.blood`, wpis w `workspace.blood`.
  - **Requires:** Rdzeń: opis dla agentów, kontrola i symulacja scenariuszy
  - **Problem:** w nowym formacie nie ma żadnej opowieści.
  - **Done when:** `ostatnia-warta.json` ma pierwszą połowę kampanii z `docs/projekt.md`: kaplicę z rozmowami przy świecy, kruchtę jako wdrożenie z rozdz. 7 interfejsu, salę stróżów z Odźwiernym, dylematy 1, 2 i 4, dwa tropy, zegar i pierwszy talent. `krypta-strozow.json` i `relikwia-kaplicy.json` zachowują mapy, imiona i teksty ze starych plików. Proza po polsku: krótka, każda osoba mówi swoim głosem, żadna odpowiedź nie jest oczywiście zła, każda porażka ma ciekawy skutek.
  - **Tests:** `review` bez uwag, 200 gier każdego scenariusza bez zapętleń, cele kalibracji starć, każda scena i odpowiedź osiągalna.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja prozy i logiki `claudeAgent/claude-fable-5-2` (medium).

- **Scenariusze: skryptorium, ossuarium, mur i zakończenia** *(orkiestrator, 2026-12-25)*
  - **Scope:** `scenarios/ostatnia-warta.json`, `scenarios/*_tests.blood`.
  - **Requires:** Scenariusze: kaplica, kruchta, sala stróżów i krótkie misje; Rdzeń: talenty
  - **Problem:** kampania nie ma drugiej połowy ani finału.
  - **Done when:** trzy starcia, dylematy 3 i 5, wszystkie cztery tropy, trzy drogi do muru, pięć zakończeń i epilog z faktów. Punkt bez powrotu jest nazwany. Żadna śmierć ani porażka nie zamyka finału.
  - **Tests:** każde zakończenie osiągnięte w symulacji i osobno nagraną listą komend; finał dostępny z każdym pojedynczym tropem; cele kalibracji z `docs/projekt.md`.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja prozy i logiki `claudeAgent/claude-fable-5-2` (medium).

- **Gra od początku do końca: jakość i dostępność** *(orkiestrator, 2026-12-25)*
  - **Scope:** `hud/`, `desk/`, `client/`, `web/`, `testy/`.
  - **Requires:** Klient WASM: odtwarzanie zdarzeń, połączenie i gra lokalna; Scenariusze: skryptorium, ossuarium, mur i zakończenia
  - **Problem:** nikt jeszcze nie przeszedł całej kampanii w przeglądarce.
  - **Done when:** kampania przejdzie w Chromium do dwóch różnych zakończeń, także przy 390 px, samą klawiaturą i z agentem jako Ilsa. `docs/interfejs.md` 9 i 10 spełnione. Znalezione usterki naprawione z testem, a punkty `docs/parytet.md` sprawdzone jeden po drugim.
  - **Tests:** nagrane przejście w CI, drzewo dostępności bez elementów bez nazwy, zrzuty każdego ekranu przy czterech szerokościach i przy 150% tekstu.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).

- **Przełączenie: Blood zamiast Rust** *(orkiestrator, 2026-12-25)*
  - **Scope:** całe repozytorium; nic innego nie idzie równolegle.
  - **Requires:** wszystkie pozostałe pozycje
  - **Problem:** obok nowej gry leży stara i to ją publikuje `pages.yml`.
  - **Done when:** znikają `crates/`, `Cargo.*`, `rustfmt.toml`, `missions/`, `tools/*.mjs`, `tools/package*.json`, stare GLB, `build-web.sh` i `.github/workflows/rust.yml`; `build-gry.sh` staje się `build-web.sh`; `pages.yml` buduje grę w Blood, uruchamia testy i publikuje ją przy każdym pushu do `main`; `shell.nix` nie ma Rust ani Node, jeśli testy ich nie potrzebują; `README.md`, `AGENTS.md`, `docs/architektura.md` i zrzut `docs/walka.png` opisują stan po zmianie, a `docs/parytet.md` znika, gdy wszystkie punkty są sprawdzone.
  - **Tests:** pełna bramka i budowanie w czystej powłoce Nix; `rg -i 'bevy|cargo|rust'` zwraca tylko historię decyzji; po publikacji strona wczytuje grę i pozwala zacząć kampanię.
  - **Model:** `claudeAgent/claude-opus-5-6` (high); recenzja `antigravity/gemini-4-neon` (high).
