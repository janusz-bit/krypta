---
name: engine-feature
description: >-
  Prowadzi dodanie albo zmianę funkcji silnika Krypty przez wszystkie pakiety, żeby zadziałała w całej grze, a nie
  tylko w rdzeniu. Użyj przed każdą zmianą typów w core/ i zawsze, gdy zadanie mówi „dodaj”, „zmień” albo „usuń” moment,
  warunek, skutek, rodzaj rzeczy, czasownik, istotę, atak, talent, czynność, zdarzenie, pole scenariusza, ekran albo
  narzędzie agenta (add an effect, condition, prop, creature, talent, action, event, scenario field, MCP tool).
---

# Funkcja silnika od typu do ekranu

Rdzeń, kontrola scenariusza, boty, opis dla agentów, stół, pasek, scena i dźwięk znają te same typy. Funkcja dodana tylko w jednym miejscu to błąd, który wyjdzie u gracza. Idź w tej kolejności i nie skracaj.

## 1. Zanim zaczniesz

- Sprawdź `docs/DECISIONS.md`: czy kierunek nie jest porzucony.
- Napisz regułę jednym zdaniem w `docs/zasady.md`, z liczbą i wyjątkiem. Jeśli się nie da, reguła jest niegotowa.
- Zmiana typu w `content`, `command`, `state` albo `view` to zmiana kontraktu: nazwij ją w PR-ze.

## 2. Którędy idzie

| Dodajesz | Rdzeń | Poza rdzeniem |
|---|---|---|
| warunek (`Cond`) | `content` → `story.met` → `director.knowable` → `review.check_conds` → `outlook` | – |
| skutek (`Effect`) | `content` → `story.affect` → `director.bestow` (dozwolony czy nie, granice) → `review.check_effects` → `outlook` (co może spowodować) | zdarzenie i jego obsługa w kliencie, jeśli widać je na ekranie |
| moment (`Moment`) | `content` (w tym `Moment.local`) → `engine.trigger` w miejscu, gdzie zachodzi → `review` → `outlook` (kiedy może ruszyć) | – |
| rodzaj rzeczy | `content` → `catalog` (nazwa) → `state` (zajmuje, zasłania, pali się) → `things` → `review` → `outlook` → `text` | `stage/board`, `client/paint`, ikona w `hud` |
| czasownik | `command` → `things.verbs`, `use_thing` → `text` → `bot` (czy go rozumie) | `desk/offer`, `hud/texts`, dźwięk |
| istota, atak | `content`, `catalog` → `battle` → `bot` → `text` | `stage/actors`, `hud/texts`, model w `tools` |
| talent | `talents` (tekst i próg) → miejsce, w którym zmienia regułę, z `p.felt` dla zapisu pokrycia → `bot` → `legal` | `desk/aim`, `hud`, animacja |
| czynność (`Action`) | `command` → `engine.perform` → `legal` (podpowiedź z rachunkiem) → `text` → `bot` | `desk/aim`, `desk/bar`, `hud/bar` |
| zdarzenie (`Event`) | `command` → miejsce, które je zapisuje, z `seen` → `text.summarize` | `client/events`: animacja, dźwięk, liczba, dymek albo jawne „nic” |
| pole scenariusza | `content` z wartością domyślną, `///` i `@Described(refers, open, kinds, min, max, least, most)` → `review` (ta sama granica, nazwa i martwe pole) | – |
| narzędzie agenta | – | `server/agent`, `server/guide`, `testy/mcp.mjs`, `docs/architektura.md` |

**Przewodnik agenta** i schemat `act` powstają z typów (`docs/architektura.md`, „Opis języka scenariuszy”): wystarczą komentarze `///` i atrybuty `@Described`, a nowy typ potrzebuje `@derive(Described)`. Ręcznie dopisujesz tylko to, czego z typów nie widać: nową mechanikę w `rules_text`, a to, co robi istota albo rzecz, w `catalog_text` (`server/guide.blood`).

Listę miejsc potwierdź kompilatorem: dodaj wariant i uruchom `blood check`. Każdy wyczerpujący `match` sam się zgłosi. `match` z `_ =>` nie zgłosi się nigdy, więc przejrzyj je ręcznie: `rg "_ =>" core/`.

## 3. Czego pilnować

- **Tajemnica.** Drużyna nie może dowiedzieć się niczego o rzeczy albo istocie, której nie odkryła: ani z widoku, ani z odmowy, ani z podpowiedzi, ani z decyzji własnego bota. Porównaj dwa światy różniące się tylko tym, czego nie widać (wzór: `core/secret_tests.blood`).
- **Podróż w środku czynności.** Po każdym `hurt` i `trigger` drużyna może być w innym miejscu. Zapamiętaj miejsce i długość dziennika, a potem pytaj `p.left(place)` i `p.travelled(since)`.
- **Rachunek.** To, co mówi karta próby, musi się zgadzać z rzutem. Liczą to te same funkcje (`*_odds`), nigdy dwie kopie.
- **Granice.** Każda liczba i każdy tekst z pliku ma granicę w `review`. Bez niej autor scenariusza wywróci grę przepełnieniem.
- **Kości.** Nowy rzut przestawia wszystkie następne, więc zmienia nagrane przejścia. To dozwolone, ale napisz o tym w PR-ze.

## 4. Gotowe, gdy

- [ ] typ, każdy wariant i pole mają komentarz `///` napisany dla autora scenariusza, a granice, `refers` i `kinds` z `@Described` zgadzają się z `review` (w komendzie: z silnikiem)
- [ ] test zachowania w pakiecie i test granicy w `review_tests`
- [ ] losowe gry (`engine_tests`, `wild_tests`) losują też nową rzecz
- [ ] jest w poligonie: użyta w `poligon/poligon.json`, zaszła i sprawdzona w `poligon/tests/poligon.json` (gdzie ją dopisać: `docs/testy.md`, „Poligon”); `blood test -k krypta.poligon` podaje, czego brakuje
- [ ] bot jej używa albo w PR-ze stoi, dlaczego nie musi
- [ ] agent dowie się o niej z `mission_guide`, a gracz z ekranu
- [ ] `docs/zasady.md` mówi to samo co kod
- [ ] co najmniej trzy celowe zepsucia nowej reguły wywracają testy
