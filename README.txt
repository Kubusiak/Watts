Watts — Ultralekki monitor zużycia prądu (W) napisany w Rust dla Windows 11
==============================================================================

Uruchomienie:
  Kliknij dwukrotnie Watts.exe.
  Pobór / ładowanie w watach pojawi się bezpośrednio na pasku zadań — także
  na zamkniętym pasku tabletowym (24 px) w laptopach 2w1 z Windows 11.

Jak otworzyć okno „Statystyki i Ustawienia”:
  1. Uruchom ponownie Watts.exe, gdy aplikacja już działa (idealne w trybie
     tabletu — 1 tapnięcie i otwiera się panel!).
  2. Lub kliknij lewym przyciskiem zieloną ikonę błyskawicy w zasobniku
     (prawy przycisk = szybkie menu podręczne z trybem zasilania).

Wszystkie funkcje (0,00% CPU w spoczynku, ~1–2 MB RAM):
  1. Kondycja baterii i parametry sprzętowe (w oknie Watts):
     - Pojemność fabryczna vs obecna (% zdrowia i % zużycia ogniw)
     - Liczba cykli ładowania, napięcie (V), prąd (A), szacowany czas pracy/do pełna
     - Odczyt sprzętowy IOCTL wykonywany tylko przy otwartym oknie (0 obciążenia w tle!)
  2. Mini-wykres historii poboru mocy na żywo:
     - Ostatnie 15–37 min (bufor pierścieniowy o stałym rozmiarze, zero alokacji)
     - Średni, minimalny i maksymalny pobór mocy
  3. Osobne profile pozycji i czcionki dla 2w1:
     - Osobne ustawienia (położenie, korekta X/Y co do 1 px, rozmiar czcionki)
       dla zamkniętego paska tabletu (24 px) oraz normalnego paska laptopa (48 px)
     - Automatyczne przełączanie przy składaniu / rozkładaniu klawiatury
  4. Formaty na pasku zadań:
     - Ze znakiem (-8.4 W / +15.2 W)
     - Tylko waty (8.4 W)
     - Waty i procent (-8.4 W  75%)
     - Waty i szacowany czas (-8.4 W · 3h20m)
  5. Alerty baterii (nienachalne, z histerezą):
     - Alert ładowania przy 80% (ochrona żywotności baterii)
     - Alert wysokiego poboru (>= 25 W na baterii przez >= 30 s)
     - Alert niskiego poziomu baterii (<= 15%)
  6. Personalizacja wyglądu:
     - Pogrubienie tekstu, opcjonalny delikatny cień pod cyframi
     - Auto kolory statusu, monochromatyczny (jak zegar) lub własny kolor
  7. Szybkie przełączanie trybu zasilania Windows 11:
     - Oszczędzanie energii / Zrównoważony / Najwyższa wydajność
       prosto z okna Watts lub z menu ikony w zasobniku
