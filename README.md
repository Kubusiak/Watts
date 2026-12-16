# ⚡ Watts

Ultralekki, natywny monitor zużycia energii (w watach) na pasku zadań **Windows 11** — napisany w **czystym Rust** (zero zewnętrznych crate'ów, wyłącznie natywne Win32 API).

Zaprojektowany specjalnie z myślą o laptopach i urządzeniach **2-w-1 / tabletach z Windows 11**: działa zarówno na standardowym pasku zadań (`48 px`), jak i na **zamkniętym (zwiniętym) pasku tabletowym (`24 px`)**, gdzie Windows ukrywa zwykłe ikony zasobnika.

---

## 📊 Lekkość i oszczędność energii

| Parametr | Zmierzona wartość |
| --- | --- |
| **Rozmiar pliku** | `~312 KB` (pojedynczy plik `Watts.exe`, bez instalatora) |
| **Zużycie CPU (spoczynek)** | **`0,00%`** (`0,0000 s` w stanie ustalonym) |
| **Zużycie RAM (Working Set)** | **`~1,55 MB`** (`~2,06 MB` pamięci prywatnej) |
| **Zewnętrzne zależności** | **Brak** (wyłącznie wbudowane biblioteki Windows) |

- Używa `SetCoalescableTimer` — nie wybudza procesora z głębokich stanów C-state.
- Całkowicie zatrzymuje odświeżanie po wygaszeniu ekranu (`GUID_CONSOLE_DISPLAY_STATE`) oraz w stanie uśpienia.
- Odczyt sprzętowy (`setupapi.dll` + `IOCTL_BATTERY_QUERY_INFORMATION`) ładuje się wyłącznie na chwilę po otwarciu okna statystyk i od razu zwalnia z pamięci.
- Okno statystyk i ustawień tworzy się na żądanie i po zamknięciu zwalnia pamięć (`SetProcessWorkingSetSize`).

---

## ✨ Funkcje

- **Obsługa zamkniętego paska tabletowego Windows 11 (24 px)** — wykrywa rzeczywistą wysokość paska z obszaru roboczego (`rcWork`), idealnie centruje odczyt na linii zegara i ikon Wi-Fi/baterii oraz automatycznie dopasowuje motyw jasny/ciemny i skalowanie DPI (Per-Monitor DPI v2).
- **Osobne profile dla trybu tabletu i laptopa** — zapamiętuje niezależne położenie, korektę X/Y (co do `1 px`) oraz rozmiar czcionki dla paska `24 px` i `48 px`, przełączając się automatycznie przy składaniu/rozkładaniu 2w1.
- **Przepuszczanie dotyku i kliknięć (`WS_EX_TRANSPARENT`)** — gest wysuwania paska w górę w trybie tabletu działa bez żadnego blokowania.
- **Kondycja baterii i parametry sprzętowe** — pojemność fabryczna vs obecna (% zdrowia i % zużycia), liczba cykli ładowania, napięcie (`V`), prąd (`A`) oraz szacowany czas pracy / do pełna (bez uprawnień administratora).
- **Mini-wykres historii poboru mocy na żywo** — ostatnie 15–37 min (stały bufor pierścieniowy bez alokacji sterty) wraz ze średnią, minimum i maksimum.
- **4 formaty wyświetlania na pasku:**
  - Ze znakiem (`-8.4 W` / `+15.2 W`)
  - Tylko waty (`8.4 W`)
  - Waty i procent (`-8.4 W  75%`)
  - Waty i szacowany czas (`-8.4 W · 3h20m`)
- **Alerty baterii (z histerezą):**
  - Alert ładowania przy **80%** (ochrona żywotności ogniw)
  - Alert wysokiego poboru (`>= 25 W` na baterii przez ponad 30 s)
  - Alert niskiego poziomu baterii (`<= 15%`)
- **Personalizacja wyglądu** — pogrubienie tekstu, delikatny cień pod cyframi oraz 7 motywów kolorystycznych.
- **Szybkie przełączanie trybu zasilania Windows 11** — *Oszczędzanie energii / Zrównoważony / Najwyższa wydajność* (natywne overlay schemes dla Modern Standby) z okna Watts i menu zasobnika.
- **Automatyczne ukrywanie** w aplikacjach pełnoekranowych (wideo/gry) oraz przy auto-ukrywanym pasku zadań.

---

## 🚀 Instalacja i obsługa

1. Pobierz gotowy plik **`Watts.exe`** z zakładki [**Releases**](../../releases).
2. Uruchom `Watts.exe` — moc w watach pojawi się od razu na pasku zadań.
3. Aby otworzyć okno **Statystyki i Ustawienia**:
   - **Kliknij ponownie `Watts.exe`**, gdy program już działa (najwygodniejsze w trybie tabletu!), **lub**
   - Kliknij lewym przyciskiem zieloną ikonę błyskawicy w zasobniku (prawy przycisk = szybkie menu).

---

## 🛠️ Kompilacja ze źródeł

Wymagany jest wyłącznie kompilator **Rust** (`x86_64-pc-windows-gnu` lub `x86_64-pc-windows-msvc`) — bez żadnych zewnętrznych paczek z crates.io:

```powershell
cargo build --release
```

Lub bezpośrednio przez `rustc`:

```powershell
rustc --edition=2021 --crate-type=bin -C opt-level=z -C lto=fat -C codegen-units=1 -C panic=abort -C strip=symbols -o Watts.exe src/main.rs
```

---

## 📄 Licencja

[MIT](LICENSE)
