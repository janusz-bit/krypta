---
name: build-game
description: >-
  Buduje grywalną opowieść w silniku Krypty od jednego zdania do gotowego scenariusza. Pomysł, mapy, postacie, rozmowy,
  starcia, próbne gry, testy i oddanie, bez pytania człowieka o szczegóły. Użyj, gdy ktoś prosi o nową grę, misję,
  kampanię, miejsce, rozmowę albo starcie, i gdy trzeba wyważyć albo poprawić istniejący scenariusz (build me a game,
  make a mission, write a quest, design an encounter, balance a fight, edit a scenario).
---

# Gra od jednego zdania

Scenariusz to jeden plik JSON. Silnik daje zasady, scenę 3D, dźwięk, zapis, boty i kontrolę, a Ty piszesz świat. Nie pytaj człowieka o szczegóły, które możesz rozstrzygnąć: wybierz, zapisz założenie i powiedz o nim na końcu.

## Czym pracujesz

| Chcesz | Z podłączonym MCP `krypta` | Z terminala |
|---|---|---|
| poznać format | `mission_guide`, potem tematy `catalog`, `rules` i `example` | te same opisy w komentarzach `core/content.blood`, liczby w `core/catalog.blood`, przykład to `EXAMPLE` w `server/guide.blood` |
| sprawdzić plik i zagrać 200 gier botami | `check_mission` | `blood run --release krypta.tools.scenario.main -- PLIK` |
| obejrzeć przebieg jednej gry | – | jw. z `--zagraj ZIARNO` |
| zagrać samemu | `start_mission`, potem `get_state` i `act` | test z komendami (niżej) |
| oddać | `save_mission` | `scenarios/<id>.json`, testy i PR |

Edytor ze szkicami, podglądem miejsc i nagranymi przejściami opisuje `docs/edytor.md`. Dopóki `mission_guide` nie wymienia tematu `editor`, tych narzędzi jeszcze nie ma.

Działający przykład każdej funkcji silnika, z nagranym przejściem, które ją sprawdza, jest w `poligon/poligon.json` i `poligon/tests/poligon.json`: szukaj po nazwie typu, np. `"type": "stand_down"`.

Zasady i liczby: `docs/zasady.md`. Wzory: `EXAMPLE` w `server/guide.blood` (jedno miejsce), `core/tale_tests.blood` (mała opowieść z rozmową i pamięcią) i kampania w `scenarios/`.

## 1. Pomysł: pięć zdań, zanim powstanie JSON

1. **Pytanie**, na które gracz odpowie czynem, np. „czy przysięga wiąże, jeśli złożono ją na kłamstwie?”. Bez odpowiedzi oczywiście dobrej.
2. **Kto czego chce.** Każdy bohater broni innej wartości (`values`), a przeciwnik ma powód, który da się zrozumieć.
3. **Co się pali, co słychać, gdzie jest ciemno.** Każde miejsce ma jeden pomysł na światło, ogień albo hałas.
4. **Co pamięta świat.** Dwa lub trzy fakty, o które później zapyta scena, rozmowa albo epilog.
5. **Czym to się kończy.** Co najmniej dwa zakończenia, do których prowadzą decyzje, a nie szczęście.

Zmieść się w skali: krótka misja to 1-3 miejsca i jedno starcie, średnia 3-5 miejsc i 2-3 starcia.

## 2. Miejsca

- Mapa mała i gęsta: 12-20 pól szerokości, co najmniej jedna pętla i dwa wejścia do każdej sali, w której się walczy.
- Światło prowadzi. Znicz stoi tam, dokąd gracz ma iść, a ciemność tam, gdzie ma się zawahać.
- Z każdej trudnej sytuacji są trzy wyjścia, np. walka, obejście i sposób z rzeczy (oliwa, dźwignia, rozmowa).
- Kolumny i wiersze liczy się od zera, od lewego górnego rogu. Współrzędne sprawdzaj wypisaną mapą, nie z pamięci.
- Rzecz, która ma znaczenie, ma nazwę i napis albo scenę. Strefa, o której nic nie mówi, bywa nie do znalezienia.

## 3. Rozmowy

- Kwestia ma jedno lub dwa zdania i mówi ją ktoś konkretny, swoim głosem. Najpierw czego chce, potem co mówi.
- Odpowiedzi to czyny albo stanowiska, a nie tony („miło”, „groźnie”). Każda ma skutek, który da się potem zauważyć.
- Próba (`check`) zawsze ma ciekawe `fail`: porażka zmienia sytuację, a nie zatrzymuje. `cost` to „udało się, ale…”.
- Gdy sprawa dotyczy wartości bohatera, wpisz `stakes`. Gracz widzi, kogo sprawa dotyczy, ale nie co ten ktoś pomyśli.
- Ta sama wiedza ma co najmniej dwa źródła. Ważna postać może zginąć, a opowieść idzie dalej.

## 4. Starcia

- Każde starcie to jedno pytanie taktyczne, np. „spalić osłonę, zgasić znicz czy obejść bokiem?”.
- Na początek dwóch zwykłych wrogów na dwoje bohaterów. Łucznik potrzebuje osłony i korytarza, mag kogoś, kto trzyma linię, a kapitan powodu, żeby stać.
- Zakończenie walki wieszaj na `down` konkretnego wroga: `battle_won` nie pada, gdy ostatni ginie w zasadzce.
- Klęska prowadzi dalej: bez sceny `party_down` drużyna budzi się w ostatnim bezpiecznym miejscu.

## 5. Kontrola i wyważenie

Powtarzaj, aż raport będzie dobry:

1. **Błędy** z kontroli popraw wszystkie, a „Uwaga:” przeczytaj i usuń albo świadomie zostaw.
2. **Raport z 200 gier:** zero gier, które utknęły albo się zapętliły; każde zakończenie i każda scena zagrana co najmniej raz; pojedyncze starcie wygrane w 55-85% gier.
3. **Za trudno?** Najpierw układ: osłona, światło, dystans, śpiący zamiast czuwającego. Dopiero potem liczba wrogów.
4. **Przeczytaj trzy przebiegi** (`--zagraj`) jak opowieść: czy widać, dlaczego coś się stało, i czy kwestie nie wyprzedzają wydarzeń.
5. **Zagraj sam** drogę, której bot nie wybierze: rozmowę do końca każdą odpowiedzią, odejście w połowie, atak na rozmówcę.

## 6. Testy

Scenariusz w `scenarios/` ma testy obok: raport z gier w granicach, każdą scenę i odpowiedź osiągalną oraz po jednym przejściu do każdego zakończenia. Pomocniki do rozmów i czynności są w testach tego katalogu, a ogólne zasady w umiejętności `testing`. Test pyta o skutek wyboru, a nie o wynik konkretnej kości.

## 7. Oddanie

Gotowe, gdy:

- [ ] kontrola nie ma błędów, a każda pozostała uwaga jest świadoma
- [ ] raport z 200 gier spełnia warunki z punktu 5
- [ ] do każdego zakończenia doszedłeś sam, komendami
- [ ] teksty są po polsku, krótkie, bez literówek i z polskimi znakami
- [ ] scenariusz jest na półce (`save_mission`) albo w PR-ze z testami

W odpowiedzi podaj: o czym jest gra w dwóch zdaniach, jak ją uruchomić, liczby z raportu, założenia, które przyjąłeś, i to, co powinien ocenić człowiek.
