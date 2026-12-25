---
name: review-change
description: >-
  Recenzja PR-a w Krypcie. Co uruchomić, czego szukać w każdym pakiecie, jakie błędy już tu były i w jakiej postaci
  oddać wynik. Użyj, gdy masz ocenić cudzą albo własną zmianę przed scaleniem, zwłaszcza w core/, server/ i client/
  (review a PR, second opinion, check before merge).
---

# Recenzja zmiany

Celem jest znaleźć to, co zepsuje grę komuś innemu, i udowodnić to uruchomieniem. Uwaga bez odtworzenia to przypuszczenie: tak ją nazwij.

## Przebieg

1. `git fetch origin GAŁĄŹ && git checkout --detach SHA`. Pracujesz na wskazanym commicie, bez zmian, commitów i komentarzy w sieci.
2. Przeczytaj pozycję w `TODO.md`, której dotyczy PR, i rozdziały `docs/`, na które się powołuje. Sprawdzaj warunki ukończenia po kolei, a nie ogólne wrażenie.
3. `blood check && blood lint && blood test`, przy `server/` także `node testy/mcp.mjs`.
4. Napisz własne próby: krótki test albo program w katalogu roboczym, poza repozytorium.
5. Zepsuj kod w co najmniej pięciu miejscach, których PR ma pilnować (umiejętność `testing`), i cofnij. Mutacja, która przeszła, jest uwagą.
6. Porównaj diff z zakresem pozycji: obce pliki, pliki próbne, druga kopia reguły, nieopisana zmiana kontraktu.

## Błędy, które tu już były

| Gdzie | Na co patrzeć |
|---|---|
| `core` | drużyna dowiaduje się o nieodkrytym (droga po skosie, ostrzeżenie, odmowa, decyzja bota); czynność z podpowiedzi, którą silnik potem odrzuca; stare numery istot i rzeczy po podróży w środku czynności; rachunek na karcie inny niż rzut; pomoc towarzysza, która działa też w walce |
| `core/review`, `outlook` | cykl w danych, który przepełnia stos; liczba bez granicy i przepełnienie; tekst z końcem wiersza albo znakiem zmieniającym kierunek pisma; poprawny scenariusz odrzucony niesłusznie |
| `core/sim`, `bot` | wynik zależny od kolejności gier; bot, który wie więcej niż gracz; gra, która grzęźnie |
| `desk`, `hud` | przycisk z poprzedniego ekranu, który nadal działa; utracony fokus; powód, którego nie widać; nachodzenie obszarów przy 390 px i tekście 150%; tekst scenariusza bez kodowania |
| `server` | jedno żądanie zatrzymuje stół; pamięć rosnąca z danych od klienta; obcy `Origin` albo `Host`; ścieżka albo dowiązanie poza katalog; zapis przerwany w połowie |
| `client` | rozjazd skrótu; zdarzenie bez obsługi; zerwanie połączenia w środku tury; stan cofający się na ekranie |
| `stage` | alokacja co klatkę; zasób, którego nie ma po utracie kontekstu |
| testy | test, który nie umie paść; próg czasu zależny od maszyny; brak sprawdzenia, że losowy przypadek w ogóle zaszedł |

## Wynik

Pierwszy wiersz: `Scalać`, `Scalać po poprawkach` albo `Nie scalać`. Potem uwagi od najcięższej:

- **P0:** awaria, utrata danych, luka bezpieczeństwa, rozjazd stanu.
- **P1:** złamana reguła z dokumentów, niespełniony warunek ukończenia, brakujący test zachowania, niestabilny test.
- **P2:** drobiazg, który warto poprawić przy okazji.

Każda uwaga: `plik:wiersz`, jak odtworzyć, co się dzieje, co powinno się dziać, propozycja. Na końcu lista mutacji z wynikiem i to, czego nie sprawdzono i dlaczego. Bez pochwał i bez uwag o guście.
