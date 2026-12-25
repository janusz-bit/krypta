# Parytet z pierwszą wersją

Co wersja w Rust i Bevy robiła dobrze i musi zostać, oraz jakich jej błędów nie wolno przenieść.
Pełny stary kod: commit `cd3939d`. Lista powstała z audytu 2026-12-25. Skreśl punkt (usuń wiersz), gdy pilnuje go test albo został sprawdzony w działającej grze.

## Musi zostać

**Rozgrywka i dane**

- P1. Rdzeń bez wejścia-wyjścia i zegara: scenariusz, ziarno i lista komend odtwarzają stan. Klient i serwer porównują skróty.
- P2. Komenda jest niepodzielna; błąd niczego nie zmienia.
- P3. Kontrola scenariusza zgłasza wszystkie błędy naraz i wskazuje je po nazwie. Limity: `id` 1-60 znaków a-z0-9-, tytuł do 60, wstęp do 600, kwestia do 400, mapa 8-32, do 4 bohaterów, do 16 wrogów w miejscu.
- P4. 200 gier botami i raport: wygrane, nierozstrzygnięte, średnie rundy i ocalali, na czym gra się zacina.
- P5. Mapa tekstowa dla agentów: współrzędne na brzegach, drużyna wielkimi literami, reszta małymi, legenda, `?` dla nieznanych pól.
- P6. Dziennik łączy kolejne kroki jednej istoty w jeden wiersz.
- P7. Widok drużyny nie zdradza niewidzianych istot, pól ani kolejki; widok mistrza gry pokazuje wszystko, także strefy i budżet.
- P8. Droga i cele uwzględniają okazyjne ataki; atak z daleka sam podpowiada najtańsze pole i po dojściu wykonuje cios.

**Serwer i agent**

- P9. Tylko `127.0.0.1`, port z `KRYPTA_PORT` (domyślnie 8787), katalog z `KRYPTA_ROOT`. Ctrl-C zamyka czysto.
- P10. Pliki gry z gotowym gzipem i `Cache-Control: no-cache`, żeby stara gra nie liczyła inaczej niż nowy serwer.
- P11. Jeden wspólny stół: przeglądarki i agenci widzą to samo. Nowa karta dostaje całość, potem same komendy; zgubiona synchronizacja naprawia się sama.
- P12. Zapisane scenariusze trafiają do katalogu dopiero po kontroli, a menu we wszystkich kartach odświeża się od razu. Identyfikator nie wyjdzie poza katalog.
- P13. Narzędzia MCP: `get_state`, `act`, `direct`, `control`, `wait_for_change` (1-50 s, domyślnie 30), `list_missions`, `mission_guide`, `check_mission`, `save_mission`, `start_mission`. Odpowiedzi to zwięzły tekst z mapą i gotowymi czynnościami, a błędy mówią, co zrobić inaczej.
- P14. Kontrola scenariusza (kilka sekund liczenia) nie zatrzymuje stołu.

**Gra w przeglądarce**

- P15. Bez serwera (GitHub Pages) gra sama przechodzi w tryb lokalny z wbudowanymi scenariuszami. Działa w podkatalogu.
- P16. Po zerwaniu połączenia próba co 1,5 s i komunikat; gdy stan się nie zmienił, gra trwa bez przerwy.
- P17. Ekran wczytywania w HTML z prawdziwym postępem i zrozumiałym błędem.
- P18. Kamera: obrót, przesuwanie, przybliżanie, szczypanie, granice, odjazd na wąskim ekranie, płynne przejście do tego, kto działa.
- P19. Podświetlenia jako obszary z jednym obrysem: ruch, zasięg, wrogowie do zaatakowania, obszar czaru, towarzysz w obszarze, droga.
- P20. Animacje jedna po drugiej, nadwyżka czasu przechodzi na następny krok; przy zaległości ponad 80 zdarzeń są pomijane.
- P21. Figurki z animacjami `idle`, `run`, `melee`, `shoot`, `cast`, `hit`, `death`, `spawn`, podstawki w barwie strony, płynny obrót, pociski, fala czaru, liczby obrażeń, pasek PW nad głową.
- P22. Mgła: nieznane pola niewidoczne, zapamiętane ciemne, przejścia płynne. Pochodnie migoczą, światło idzie za drużyną, są cienie. Obraz najwyżej 2 piksele na punkt.
- P23. Autorzy i licencje w grze i w repozytorium: MIT, KayKit CC0, Lorc CC BY 3.0, Alegreya OFL, zdanie o SRD 5.2.1 dosłownie po angielsku.
- P24. Każdy push do `main` uruchamia testy, buduje grę i publikuje ją na GitHub Pages.

## Błędy, których nie wolno przenieść

1. Pudło z daleka nie budziło wroga i dawało nieskończone strzały z ułatwieniem.
2. Czar obejmował pola dalej niż opisane 2.
3. Osłona liczyła się na innej linii niż wzrok, więc strzał omijał skrzynie.
4. Przejście przez towarzysza kosztowało 1, a cofnięcie z jego pola zabierało ruch.
5. Droga, która dwa razy wychodziła z zasięgu tego samego wroga, liczyła dwa okazyjne ataki.
6. Powtórzone identyfikatory przybyszów psuły nazwy (`x-2-3`), a przybysz mistrza gry mógł zająć nazwę z wyzwalacza.
7. Bot nie doliczał wrażliwości, nie rzucał czaru między dwóch wrogów i nie sprintował z resztką ruchu przed gruzem.
8. Boty w symulacji znały całą mapę, więc przechodziły misje, w których człowiek nie miałby wskazówki.
9. Mapa tekstowa gubiła istoty powyżej 25.
10. Serwer wpuszczał każdą stronę z `localhost` na innym porcie. Sprawdzaj cały `Origin` i `Host`.
11. Brak limitów: wielkość wiadomości, długość historii, teksty i liczby od mistrza gry.
12. Odpowiedź dla agenta powstawała już po zwolnieniu stołu, więc mogła opisywać cudzy ruch.
13. `wait_for_change` z numerem sprzed restartu serwera wisiał cały limit czasu.
14. Lista misji brała też pliki bez `.json`.
15. Komenda zgubiona przy zerwaniu połączenia blokowała grę do odświeżenia strony.
16. Błąd przy samym otwieraniu połączenia zostawiał gracza na ekranie wczytywania.
17. Pominięcie zaległych animacji zostawiało dymek na ekranie na zawsze.
18. Plansza za ekranem powitalnym pokazywała stan po pierwszych turach wrogów, a potem się cofała.
19. Portret rozmówcy dobierało imię, a nie identyfikator.
20. Paski i liczby istot za kamerą zastygały na ekranie.
21. Dziennik ucinał starsze wpisy bez możliwości ich przeczytania.
22. Pierwsze dotknięcie „uzbrajało” pole na zawsze: po ruchu agenta następne wykonywało czynność bez podglądu.
23. Brak przybliżania strony, klawiatury na ekranach menu, obsługi czytnika i jakiegokolwiek powodu przy nieaktywnym przycisku.
24. Skrypt budowy działał tylko z GNU `stat`.
