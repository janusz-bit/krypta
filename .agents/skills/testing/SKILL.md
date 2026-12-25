---
name: testing
description: >-
  Jak pisać, uruchamiać i sprawdzać testy w Krypcie. Wybór poziomu, gotowe pomocniki każdego pakietu, własności na
  losowych danych, celowe zepsucia i testy, które nie zależą od szybkości maszyny. Użyj, gdy piszesz albo poprawiasz test,
  naprawiasz błąd, test pada tylko czasem albo trwa za długo, oraz przed PR-em, żeby udowodnić, że testy coś łapią
  (write tests, fix a bug, flaky test, slow test, mutation check, property test, coverage).
---

# Testy w Krypcie

Zasady i poziomy: `docs/testy.md`. Tu jest warsztat.

## Pętla

```sh
blood test -k "beczka"                 # jeden temat; pierwszy raz ma paść
blood test -k krypta.core              # pakiet
blood check && blood lint && blood test   # bramka
blood test --slowest 10                # nic powyżej 8 s
node testy/mcp.mjs                     # po zmianie w server/ albo w protokole
```

- `blood test` sprawdza tylko kod osiągalny z testów, dlatego przed PR-em zawsze `blood check`.
- `blood test --seed 7 -k NAZWA` powtarza jeden przypadek testu z ziarnem, `--seeds 0:200` szuka następnych.
- Nazwy funkcji pomocniczych są wspólne dla całej przestrzeni nazw, także między plikami testów. Zanim dopiszesz swoją, sprawdź `rg "priv fn NAZWA" PAKIET/`.

## Gotowe pomocniki

| Pakiet | Pomocnik | Co daje |
|---|---|---|
| `core` | `hall(mapa, wejście, bohaterowie, istoty)`, `hero`, `foe`, `at`, `OPEN` | mały scenariusz z jednej sali (`engine_tests`) |
| | `fresh(scenariusz, Setup { seed })` | gra i dziennik otwarcia |
| | `duel(scenariusz, "bran")` | walka, w której zaczyna podany bohater, a wróg słucha testu |
| | `run`, `act_now` | komenda, która musi się udać |
| | `refusal(gra, czynność)` | powód odmowy; sam sprawdza, że stan się nie zmienił |
| | `assert_sane`, `assert_discreet`, `assert_honest` | niezmienniki po każdej komendzie |
| | `stage`, `cue`, `after`, `true_after` | sceny i skutki (`story_tests`) |
| | `spoiled(oczekiwane uwagi) { mut s => … }` | zepsuty scenariusz w kontroli (`review_tests`) |
| | `disguised`, `assert_secretive` | dwa światy różniące się tylko tajemnicą (`secret_tests`) |
| `desk`, `hud` | `Browser`: `browse(scenariusz, ziarno)`, `click`, `mouse`, `tap`, `keyboard`, `shown` | udawana przeglądarka: zdarzenia, polecenia i HTML (`hud/browser_tests`) |
| | `krypta.hud.sample.*` | gotowe ekrany do sprawdzania HTML-a |
| `stage` | `Gpu.Record`, `loaded`, `many_frames` | scena na warstwie, która zapisuje wywołania karty |
| `server` | `Lab.open`, `lab.call`, `card`, `asked`, `use_tool`, `put` | prawdziwy reaktor HTTP z siecią, dyskiem i zegarem w pamięci |

## Wzór: własność na losowych grach

```blood
test "odmowa nie zmienia skrótu" (seed: u64) {
    let dice = Rng.new(seed.to_u32())
    let (g, _) = fresh(crypt(dice, false), Setup { seed: seed.to_u32() })
    for _ in 0..60 {
        let before = g.checksum()
        try { let _ = g.apply(.Act(offered(g, mut dice)))? } catch { Refusal { why } => {
            assert !why.is_empty() && g.checksum() == before
        } }
        assert_sane(g)
    }
}
```

Test z ziarnem ma też policzyć, że to, o co pyta, w ogóle się zdarzyło (`assert refused > 20`). Inaczej przejdzie, nic nie sprawdziwszy.

## Dowód, że test działa

1. Znajdź warunek, którego test ma pilnować.
2. Zepsuj go w jednym miejscu: odwróć porównanie, usuń wiersz, zamień granicę o jeden, pomiń przypadek.
3. Uruchom tylko ten zakres (`-k`) i sprawdź, że pada **właściwy** test z czytelnym powodem.
4. Cofnij zmianę i sprawdź `git diff`.

Mutacja, która przeszła, to brakujący test, a nie powód do wzruszenia ramion. Najczęściej ucieka: zły bohater albo wróg, brzeg zakresu, kolejność w remisie, drugi raz tej samej rzeczy, stan po podróży, przypadek pustej listy.

## Test, który pada czasem

- Szuka zegara, `sleep`, prawdziwej sieci albo progu w milisekundach: podstaw warstwę (`std.sys.Clock.Test`, `Lab`, `std.sys.MemFs`) albo zmierz co innego, np. liczbę kroków zamiast czasu.
- Zależy od kolejności kart, plików albo kluczy mapy: posortuj w kodzie, nie w teście.
- Nigdy nie dodawaj powtórzenia ani dłuższego czekania. Jeśli nie umiesz go naprawić od razu, zgłoś P1.
