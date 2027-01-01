<!-- header:start -->
<h1 align="center">FS Addon Toolkit</h1>

<p align="center">
  <a href="https://redzikowski.com/portfolio/fsaddontoolkit"><img src="docs/readme/icon.png" alt="FS Addon Toolkit" width="128" height="128"></a>
</p>

<p align="center">
  <strong>Dodatki do Microsoft Flight Simulator 2024 włączane jednym kliknięciem – z bibliotek na dowolnych dyskach, z miniaturami, mapą lotnisk, profilami i planem lotu.</strong><br>
  <em>Microsoft Flight Simulator 2024 add-ons switched on with one click – from libraries on any drive, with thumbnails, an airport map, profiles and a flight plan.</em>
</p>

<p align="center">
  <a href="https://redzikowski.com/portfolio/fsaddontoolkit"><img alt="download" src="https://img.shields.io/github/v/release/BlackSingularities/FSaddonToolkit?label=download&color=fe7d37&filter=v*"></a>
  <a href="https://buycoffee.to/adamredzikowski"><img alt="support buycoffee.to" src="https://img.shields.io/badge/support-buycoffee.to-ff5f5f"></a>
  <a href="https://paypal.me/AdamRedzikowski"><img alt="support PayPal" src="https://img.shields.io/badge/support-PayPal-0070ba"></a>
  <img alt="Windows 10+" src="https://img.shields.io/badge/Windows-10%2B-0078D4">
</p>

<p align="center">
  <img src="docs/readme/screenshot-1.webp" alt="Pulpit: aktywne dodatki, kategorie, profile i wolne miejsce na dyskach" width="860">
</p>
<!-- header:end -->

Menedżer dodatków **Community** dla **Microsoft Flight Simulator 2024** (i 2020) na Windows, napisany w **Rust + Tauri 2**.

Dodatki mogą leżeć na dowolnych dyskach – w folderze Community albo w **bibliotekach** (np. `H:\Dodatki`). Włączenie dodatku z biblioteki tworzy w Community **połączenie katalogu** (junction) do jego folderu, wyłączenie usuwa samo łącze. Pliki nie są kopiowane ani usuwane, a symulator widzi tylko to, co jest włączone – wczytuje się szybciej i zużywa mniej pamięci.

## Dla wspierających

Aplikację może pobrać każdy, ale bez kodu wysłanego na e-mail nie da się jej aktywować. Dostęp dostają osoby, które wsparły projekt: [buycoffee.to](https://buycoffee.to/adamredzikowski) albo [PayPal](https://paypal.me/AdamRedzikowski). Przy wsparciu wpisz w wiadomości swój adres e-mail albo wyślij go na kontakt@redzikowski.com. Jeden dostęp działa w czterech aplikacjach do MSFS: LiDAR Terrain Manager, OpenTakeoff, FS Addon Toolkit i FS Opendata Scenery. Kod wpisany w jednej odblokowuje pozostałe na tym komputerze.

Robię te aplikacje sam, po godzinach. Wkładałem w nie mnóstwo czasu bez żadnego zwrotu, a w zamian często dostawałem negatywne oceny. W takiej formie ta praca przestała być tego warta, więc rozwijam je dalej dla osób, które ją wspierają.

Masz już FS Addon Toolkit? Dodatki, biblioteki i profile zostają na dysku bez zmian, a włączone dodatki nadal działają w symulatorze.

## For supporters (English)

Anyone can download the app, but it cannot be activated without a code sent by e-mail. Access is for people who have supported the project: [buycoffee.to](https://buycoffee.to/adamredzikowski) or [PayPal](https://paypal.me/AdamRedzikowski). Put your e-mail address in the message when you support, or send it to kontakt@redzikowski.com. One access works in four MSFS apps: LiDAR Terrain Manager, OpenTakeoff, FS Addon Toolkit and FS Opendata Scenery. A code entered in one unlocks the others on that computer.

I make these apps alone, after hours. I put a great deal of time into them with nothing in return, and often got negative ratings instead. In that form the work was no longer worth it, so I keep developing them for the people who support it.

## Jak to działa

| Gdzie leży pakiet | Włączenie | Wyłączenie |
| --- | --- | --- |
| Biblioteka (dowolny dysk) | łącze `Community\pakiet` → `Biblioteka\pakiet` | usunięcie łącza |
| Bezpośrednio w Community | – (jest włączony) | przeniesienie do `Community (wyłączone)` obok, ten sam dysk |
| Łącze z innego narzędzia | – | usunięcie łącza, pakiet zostaje zapamiętany |

- Połączenia katalogów działają **bez uprawnień administratora** i między dyskami lokalnymi. Dla dysków sieciowych można przełączyć tryb na dowiązania symboliczne (wymaga trybu dewelopera Windows).
- Łącza są usuwane zawsze jako łącza – aplikacja odmawia usunięcia zwykłego folderu w miejscu łącza.
- Bibliotekom można nadać własne nazwy, a jedna biblioteka może łączyć kilka folderów (także na różnych dyskach).
- Przy pierwszym uruchomieniu aplikacja sprawdza, dokąd prowadzą istniejące łącza w Community (np. z MSFS Addons Linker), i proponuje te foldery jako biblioteki.
- Instalacja jest wykrywana z `UserCfg.opt` (`InstalledPackagesPath`) dla Steam i Microsoft Store; MSFS 2024 czyta także `Community2024`.

## Funkcje

- **Dodatki** – kafelki z miniaturami albo tabela; kategorie: samoloty, lotniska, sceneria, malowania, narzędzia, biblioteki obiektów; filtry stanu, źródła i ulubionych; wyszukiwanie po nazwie, twórcy, ICAO, mieście i tagach; zaznaczanie z Ctrl/Shift i operacje grupowe.
- **Szczegóły pakietu** – galeria miniatur (ContentInfo, malowania), warianty z `aircraft.cfg`, lotniska z mini-mapą, zależności (z `manifest.json` i dodawane ręcznie) i „wymagany przez”, notatki, tagi, własna kategoria, ulubione i blokada, `manifest.json`, informacje o wydaniu.
- **Mapa** – lotniska odczytane z plików BGL scenerii (rekordy lotnisk), dla pozostałych kod odgadnięty z nazwy paczki i współrzędne z wbudowanej bazy 78 tys. lotnisk (OurAirports). Pojedyncze punkty, zaznaczanie lotnisk przeciągnięciem i włączanie zaznaczonych, przełączanie z dymka, włącz/wyłącz wszystko w widoku, podkład ciemny, jasny, OSM i satelitarny, nakładka radaru opadów (RainViewer).
- **Przygotuj lot** – start, cel, promień i korytarz trasy: włączone zostają tylko scenerie lotnisk w pobliżu (oraz wybrany samolot), reszta lotnisk jest wyłączana. Wynik można zapisać jako profil. Odległości w km, milach morskich (NM) albo milach.
- **Profile** – zapamiętane zestawy dodatków z podglądem zmian przed zastosowaniem, trybem „tylko dodaj”, aktualizacją z bieżącego stanu, eksportem i importem (`.fsat-profile.json`), opcjonalnie ze stanem pakietów oficjalnych.
- **Tryb lekki** – wyłącza wszystko poza zablokowanymi pakietami.
- **Oficjalne** – pakiety Marketplace, DLC i zawartość strumieniowana z `Content.xml` (`Activated` / `UserDisabled`). Zmieniane są tylko konkretne atrybuty, przed każdym zapisem powstaje kopia zapasowa (20 ostatnich), plik można zabezpieczyć przed nadpisaniem przez symulator.
- **Zależności** – przy włączaniu dodatku wyłączone pakiety, których wymaga (także pośrednio), włączają się razem z nim (pytanie, automatycznie albo wcale); przy wyłączaniu ostrzeżenie, jeśli pakiet jest jeszcze potrzebny; profile dołączają zależności. Brakujące zależności (np. biblioteki obiektów) można dodać ręcznie w karcie dodatku.
- **Kondycja** – zerwane łącza, paczki rozpakowane w dodatkowym folderze (wyciąganie jednym kliknięciem), foldery bez manifestu, archiwa w Community, duplikaty i kilka włączonych kopii, wyłączone lub brakujące zależności, konflikty tego samego lotniska, brak `layout.json` (odtwarzanie jak MSFSLayoutGenerator), niedostępne biblioteki.
- **Instalacja** – archiwa ZIP (natywnie), RAR i 7z (7-Zip albo `tar.exe` z Windows 11) oraz foldery, także przez przeciągnięcie na okno; wykrywanie pakietów schowanych w podfolderach, wybór podfolderu na nowe dodatki, aktualizacja zainstalowanych tam, gdzie leżą – bez zmiany łączy i stanu włączony/wyłączony (stare wersje trafiają do kosza).
- **Przenoszenie** – pakiety z Community do biblioteki albo między dyskami z paskiem postępu; włączone pakiety po przeniesieniu są podpinane z powrotem.
- **Historia** – każdą partię zmian (włączenia, wyłączenia, przeniesienia, pakiety oficjalne) można cofnąć, także skrótem Ctrl+Z.
- **Bezpieczeństwo** – blokada zmian przy uruchomionym symulatorze, kosz zamiast trwałego usuwania, atomowe zapisy plików.
- Wskaźnik działania symulatora i przycisk uruchomienia (Steam / Microsoft Store), wolne miejsce na dyskach, motyw ciemny i jasny z pięcioma akcentami, interfejs polski i angielski.

### Skróty

`1`–`8` widoki · `Ctrl+F` szukaj · `Ctrl+A` zaznacz wszystko · `Ctrl+Z` cofnij · `F5` odśwież · `Esc` zamknij

## Pobieranie i aktualizacje

Instalator, MSI i wersja przenośna są dostępne na [redzikowski.com/portfolio/fsaddontoolkit](https://redzikowski.com/portfolio/fsaddontoolkit) i w [wydaniach na GitHubie](https://github.com/BlackSingularities/FSaddonToolkit/releases). Aplikacja sama sprawdza nowe wersje przez `redzikowski.com/api/github/repos/BlackSingularities/FSaddonToolkit/releases/latest` i podmienia instalację albo plik przenośny.

Wymagania: Windows 10 lub 11 x64 z WebView2 (w Windows 11 jest wbudowany).

## Budowanie

```bash
npm ci
npx tauri dev      # uruchomienie z podglądem zmian
npx tauri build    # instalatory w src-tauri/target/release/bundle
```

Testy:

```bash
cd src-tauri && cargo test
```

Test skanu prawdziwej instalacji (tylko odczyt):

```bash
cd src-tauri && FSAT_LIB="H:\Dodatki" cargo test --release real_scan -- --ignored --nocapture
```

Biblioteki interfejsu (Leaflet, ikony Lucide) są skopiowane do `ui/vendor` i `ui/icons.js` skryptem `npm run vendor`. Bazę lotnisk odświeża `python scripts/build-airports.py`.

Nowe wydanie powstaje wyłącznie po wypchnięciu tagu wersji (`v1.2.3`) – workflow `.github/workflows/build.yml` buduje instalator (Inno Setup), MSI i wersję przenośną.

## Struktura

| Plik | Zawartość |
| --- | --- |
| `src-tauri/src/sim.rs` | wykrywanie instalacji, `UserCfg.opt`, `Content.xml`, proces symulatora, dyski |
| `src-tauri/src/links.rs` | połączenia katalogów i dowiązania, bezpieczne usuwanie łączy |
| `src-tauri/src/package.rs` | odczyt pakietu: manifest, layout, miniatury, warianty, kategoria, generator `layout.json` |
| `src-tauri/src/bgl.rs` | rekordy lotnisk z plików BGL |
| `src-tauri/src/airports.rs` | wbudowana baza lotnisk i odgadywanie kodów z nazw |
| `src-tauri/src/engine.rs` | skan, włączanie, wyłączanie, przenoszenie, cofanie |
| `src-tauri/src/official.rs` | pakiety oficjalne w `Content.xml` |
| `src-tauri/src/official_map.rs` | oficjalne lotniska edycji i World Update na mapie |
| `src-tauri/src/health.rs` | kontrola kondycji |
| `src-tauri/src/install.rs` | instalacja z archiwów i folderów |
| `src-tauri/src/store.rs` | ustawienia, profile, historia (zapisy atomowe) |
| `ui/` | interfejs (HTML, CSS, JavaScript bez bundlera) |

## Podziękowania

- Byron Swart (OzoneFly) – lotniska bez kodu ICAO, oficjalne lotniska z edycji i World Update na mapie, ignorowanie uwag w Zdrowiu. / *Airports without ICAO codes, official edition and World Update airports on the map, Health ignore/restore.*

## Licencja

MIT. Baza lotnisk: [OurAirports](https://ourairports.com/data/) (domena publiczna). Mapa: Leaflet (BSD-2), podkłady Esri i OpenStreetMap. Ikony: Lucide (ISC).

Microsoft Flight Simulator jest znakiem towarowym Microsoft Corporation. Projekt nie jest powiązany z Microsoft ani Asobo Studio.

## Plakaty

<!-- posters:start -->
<p align="center">
  <img src="docs/posters/windows.png" alt="FS Addon Toolkit – Windows" width="460">
</p>

<p align="center"><a href="https://redzikowski.com/portfolio/fsaddontoolkit">redzikowski.com/portfolio/fsaddontoolkit</a></p>
<!-- posters:end -->
