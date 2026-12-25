# Decyzje

Rozstrzygnięte kierunki, najnowsze na górze. Przeczytaj przed propozycją zmiany technologii, zakresu albo stylu.
**W** to polecenie właściciela. **O** to wybór orkiestratora przy projektowaniu; właściciel może go zmienić jednym zdaniem.

## Porzucone

- **2026-12-25 (W): Rust, Bevy i Node.** Całość przechodzi na Blood. Stary kod znika w ostatnim kroku przenosin; zostaje w historii (`cd3939d`).
- **2026-12-25 (O): interfejs rysowany na płótnie.** Nie da się go obsłużyć klawiaturą ani czytnikiem. Zastępuje go HTML nad sceną.
- **2026-12-25 (O): liczba sympatii i suwak dobra i zła.** Relacje to zapamiętane fakty.
- **2026-12-25 (O): ułatwienie i utrudnienie jako dwa rzuty.** Okoliczności to dodawane liczby, a dwa rzuty daje tylko iskra. Rachunek mieści się w jednym zdaniu.
- **2026-12-25 (O): przełącznik skradania się.** Bez kosztu byłby zawsze włączony. Ciszę daje pójście osobno, a jej ceną jest rozdzielenie drużyny.

## Wstrzymane

Brak.

## Przyjęte

- **2026-12-25 (W): oprogramowanie produkcyjne.** Stabilne, w pełni przetestowane, gotowe do wdrożenia, bez obejść i dróg na skróty. Co to znaczy na co dzień, mówi rozdział „Standard” w [AGENTS.md](../AGENTS.md).
- **2026-12-25 (W): scena testowa z każdą funkcją silnika** i całym językiem scenariuszy, sprawdzana automatycznie. Zastosowanie: poligon w [testy.md](testy.md).
- **2026-12-25 (W): edytor w pełni sterowany przez agenta.** Właściciel prosi o grę, a agent buduje ją sam, bez jego udziału. Zastosowanie: [edytor.md](edytor.md).
- **2026-12-25 (O): edytor to operacje na dokumencie, a nie ekran.** Agent i przeglądarka wysyłają te same zmiany do tego samego kodu, więc nie da się zrobić funkcji dostępnej tylko myszą.
- **2026-12-25 (O): opis języka scenariuszy powstaje z typów.** Z niego biorą się przewodnik agenta, formularze edytora i lista rzeczy, które musi mieć poligon.
- **2026-12-25 (O): nowa gra trafia na stronę przed edytorem w przeglądarce.** Edytor potrzebuje serwera, a strona publiczna go nie ma, więc gracze nie muszą na niego czekać.
- **2026-12-25 (W): język Blood** z <https://github.com/anomalyco/blood>.
- **2026-12-25 (W): przepis na drużynowe RPG** jako podstawa projektu. Zastosowanie: [projekt.md](projekt.md).
- **2026-12-25 (W): praca przez orkiestratora** z doborem modeli do zadań. Zasady: [TODO.md](../TODO.md).
- **2026-12-25 (O): skala „mała gra”** z przepisu: jedna krypta, 3 bohaterów, 5 starć, 2 progi rozwoju, ok. 2 godziny.
- **2026-12-25 (O): Blood 0.0.22 przypięty.** Język przed 1.0 zmienia się bez zgodności wstecz. Aktualizacja to osobny PR.
- **2026-12-25 (O): scena 3D zostaje.** WebGL2 z Blood, modele KayKit (CC0). JavaScript tylko pośredniczy w tym, czego WASM nie umie.
- **2026-12-25 (O): do ostatniego kroku publikowana jest stara gra.** Nowa trafia na stronę jednym PR-em, gdy przejdzie cały scenariusz.
- **2026-12-24 (W): licencja MIT, publikacja na GitHub Pages**, zasady oparte na SRD 5.2.1 z wymaganym zdaniem o licencji, tekst po polsku.
