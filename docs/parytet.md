# Parytet z pierwszą wersją

Co wersja w Rust i Bevy robiła dobrze i musi zostać, oraz jakich jej błędów nie wolno przenieść.
Pełny stary kod: commit `cd3939d`. Lista powstała z audytu 2026-12-25. Skreśl punkt (usuń wiersz), gdy pilnuje go test albo został sprawdzony w działającej grze.

## Musi zostać

**Rozgrywka i dane**

- P1. Rdzeń bez wejścia-wyjścia i zegara: scenariusz, ziarno i lista komend odtwarzają stan. Klient i serwer porównują skróty.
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

- P23. Autorzy i licencje w grze i w repozytorium: MIT, KayKit CC0, Lorc CC BY 3.0, Alegreya OFL, zdanie o SRD 5.2.1 dosłownie po angielsku.
- P24. Każdy push do `main` uruchamia testy, buduje grę i publikuje ją na GitHub Pages.

## Błędy, których nie wolno przenieść

10. Serwer wpuszczał każdą stronę z `localhost` na innym porcie. Sprawdzaj cały `Origin` i `Host`.
11. Brak limitów: wielkość wiadomości, długość historii, teksty i liczby od mistrza gry.
12. Odpowiedź dla agenta powstawała już po zwolnieniu stołu, więc mogła opisywać cudzy ruch.
13. `wait_for_change` z numerem sprzed restartu serwera wisiał cały limit czasu.
14. Lista misji brała też pliki bez `.json`.
19. Portret rozmówcy dobierało imię, a nie identyfikator.
21. Dziennik ucinał starsze wpisy bez możliwości ich przeczytania.
22. Pierwsze dotknięcie „uzbrajało” pole na zawsze: po ruchu agenta następne wykonywało czynność bez podglądu.
23. Brak przybliżania strony, klawiatury na ekranach menu, obsługi czytnika i jakiegokolwiek powodu przy nieaktywnym przycisku.
