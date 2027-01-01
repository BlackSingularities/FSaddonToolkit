# Zmiany

## 2.0.0

- Ekran aktywacji ma przycisk „Włącz wszystkie lotniska”, który działa bez kodu. Po aktualizacji nikt nie zostaje z częścią wyłączonych lotnisk do czasu otrzymania dostępu.
- Razem z lotniskami włączają się pakiety, których wymagają (chyba że w ustawieniach zależności mają zostać bez zmian). Samoloty i pozostałe dodatki zostają bez zmian.

## 1.12.0

- Aplikacja jest teraz dla osób, które wspierają projekt. Pobrać może ją każdy, a do działania potrzebuje kodu z maila.
- Jeden dostęp działa w czterech aplikacjach do MSFS: LiDAR Terrain Manager, OpenTakeoff, FS Addon Toolkit i FS Opendata Scenery. Kod wpisany w jednej odblokowuje pozostałe na tym komputerze.
- Dotychczasowe dodatki, biblioteki i profile zostają na dysku bez zmian, a włączone dodatki nadal działają w symulatorze.
- Po aktywacji aplikacja działa do 30 dni bez internetu.

## 1.11.0

- Instalacja aktualizuje dodatek tam, gdzie leży, także w podfolderze biblioteki i gdy jest wyłączony. Łącze w Community i stan włączony/wyłączony zostają, nie powstaje druga kopia. Nowe dodatki można od razu zainstalować do podfolderu (np. Hiszpania\Galicja).
- Stara wersja trafia do kosza dopiero, gdy nowa stoi na miejscu, a przerwana aktualizacja jest cofana przy następnym uruchomieniu. Przy uruchomionym symulatorze zainstalowane dodatki nie są podmieniane.
- Współpraca z LiDAR Terrain Managerem (opcjonalna): jego foldery robocze nie pokazują się jako dodatki, a biblioteka jest przeglądana do pięciu poziomów podfolderów.

## 1.10.0

- Foldery z dodatkami spoza Community są teraz łatwe do znalezienia: przycisk „Dodaj folder z dodatkami” jest w widoku Dodatki, w kreatorze pierwszego uruchomienia i na pulpicie (podpowiedź znika po dodaniu folderu, można ją też ukryć). Dodatki z takiego folderu włącza się i wyłącza jednym kliknięciem, pliki zostają na miejscu.
- Ustawienia wyjaśniają, że folder pakietów symulatora pochodzi z UserCfg.opt i dlatego nie da się go zmienić w aplikacji, a obok jest przycisk dodania własnego folderu.

## 1.9.1

- Poprawka: w widoku „Wszystkie” dodatki mogły pojawiać się podwójnie (jedna kopia wyszarzona, druga włączona). Działo się tak, gdy biblioteka obejmowała folder Community albo była dodana przez junction lub dowiązanie.

## 1.9.0

- Mapa pokazuje też lotniska bez kodu ICAO: prywatne lądowiska, lądowiska dla śmigłowców i lotniska własne. Wystarczy, że mają nazwę i współrzędne.
- Lepsze rozpoznawanie kodu i nazwy lotniska: z historii zawartości, manifestu i nazwy folderu. Pakiety nawigacyjne Navigraph (CUSTOM_NAVDATA) nie trafiają na mapę.
- Oficjalne, ręcznie robione lotniska z zainstalowanej edycji MSFS 2024 i z World Update 1–23 są na mapie niebieskie (zależnie od włączonych pakietów). Lotniska z Community: zielone, gdy włączone, i szare, gdy wyłączone.
- Zdrowie: pojedyncze uwagi można zignorować i później przywrócić.
- Te zmiany przygotował Byron Swart (OzoneFly). Dziękujemy!

## 1.8.2

- Nowy instalator (Inno Setup). Poprzedni niektóre antywirusy błędnie brały za złośliwy. Aktualizacja trafia do tego samego folderu, a ustawienia, profile i historia zostają.

## 1.8.1

- Obok „Postaw kawę” jest teraz także link PayPal do wsparcia rozwoju.

## 1.8.0

- Krzyżyk w polu wyszukiwania (Dodatki, Oficjalne) czyści je jednym kliknięciem.
- Biblioteki: nazwę zmienia się wprost w Ustawieniach (ikona ołówka albo kliknięcie w nazwę) – nie musi być nazwą folderu.
- Łączenie bibliotek: jedna biblioteka może obejmować kilka folderów, także na różnych dyskach. Folder dołącza się przyciskiem „+” albo łączy całą bibliotekę z inną; dodatkowy folder można potem wydzielić z powrotem albo odłączyć.
- Nowe ustawienie „Malowania przy wyłączaniu samolotu” (Ustawienia → Działanie): pytaj, wyłączaj razem z samolotem albo zostaw włączone.
- Mapa: nakładka radaru opadów (RainViewer) – przycisk „Radar” nad mapą, z godziną ostatniego obrazu; odświeża się co kilka minut.
- Poprawka: karta szczegółów otwarta z mapy (przycisk „Szczegóły”) była przykryta przez mapę.

## 1.7.0

- Jednostka odległości do wyboru: kilometry, mile morskie (NM) albo mile – w „Przygotuj lot” (obok promienia i korytarza) i w Ustawieniach → Wygląd. Dotyczy odległości startu od celu, promienia, korytarza trasy i listy pasujących lotnisk.

## 1.6.0

- Zarządzanie zależnościami: przy włączaniu dodatku wyłączone pakiety, których wymaga (także pośrednio), włączają się razem z nim – z pytaniem, automatycznie albo wcale (Ustawienia → Działanie).
- Przy wyłączaniu pakietu, którego potrzebują inne włączone dodatki, pojawia się ostrzeżenie z ich listą (wyłącz mimo to / wyłącz też je).
- Zależności można dodawać ręcznie w karcie dodatku (np. bibliotekę obiektów, której twórca nie wpisał w manifest.json) i usuwać je; Kondycja i „Wymagany przez” biorą je pod uwagę.
- Profile włączają zależności swoich dodatków i nie wyłączają pakietów, które są nadal potrzebne.

## 1.5.3

- Kondycja, komunikaty o błędach, wyniki napraw i etykiety zadań w tle są po angielsku, gdy aplikacja jest po angielsku (wcześniej przychodziły z backendu zawsze po polsku).
- Po zmianie języka w ustawieniach lista problemów w Kondycji odświeża się w nowym języku.
- Starsze wpisy historii zapisane po polsku wyświetlają się w bieżącym języku.

## 1.5.2

- Język aplikacji idzie za językiem systemu: poza polskim Windowsem aplikacja startuje po angielsku (wcześniej zawsze po polsku). Wybór w ustawieniach ma pierwszeństwo.
- Instalator domyślnie po angielsku; po polsku tylko na polskim Windowsie.

## 1.5.1

- Aktualizacja z poziomu aplikacji nie kończy się już błędem 740: instalator uruchamia się z oknem uprawnień administratora (UAC).
- Instalator ma polskie napisy także na stronie ponownej instalacji i przy WebView2 (wcześniej były tam puste pola).

## 1.5.0

- Plan lotu z SimBrief (opcjonalnie): w „Przygotuj lot” przycisk „Wczytaj z SimBrief” pobiera ostatni plan pilota – start, cel, lotniska zapasowe (celu, startu i na trasie) i dobiera zainstalowany samolot. Nazwę pilota albo Pilot ID ustawia się w ustawieniach.
- Nowy widok profili: kolorowy awatar, skład według kategorii, zgodność z bieżącym stanem z podglądem, ile dodatków zostanie włączonych i wyłączonych, rzadsze akcje w menu „⋯”, karta „Zapisz bieżący stan jako nowy profil”.
- Dopracowany wygląd: spójna skala tekstu i odstępów, czytelne kolory kategorii w jasnym motywie, wyraźny fokus klawiatury, własne listy rozwijane, równe kolumny liczb, rozmiar dodatku zawsze widoczny na kafelku.
- Szkielet widoku zamiast pustego ekranu przy pierwszym skanie; pusty stan prowadzi od razu do dodania biblioteki, instalacji albo wyczyszczenia filtrów.
- Poprawka: znaczniki trasy na mapie były za duże i przesunięte względem okręgów.

## 1.4.0

- Zgłaszanie błędów i sugestii: nowa pozycja „Zgłoś błąd lub sugestię” – opis trafia prosto do autora przez redzikowski.com, e-mail jest opcjonalny.
- Po nieoczekiwanym zamknięciu aplikacja przy następnym uruchomieniu proponuje wysłanie raportu o błędzie – tylko za zgodą użytkownika.

## 1.3.2

- Bez żadnych wzmianek o GitHubie w aplikacji: nowy adres serwera aktualizacji, komunikaty błędów bez nazw zewnętrznych serwerów.

## 1.3.1

- Komunikat o nowej wersji bez listy zmian, linków i informacji, skąd pobierana jest aktualizacja.

## 1.3.0

- Nowy pulpit: kafelki z najważniejszymi liczbami (aktywne, ładowany rozmiar, lotniska i kraje, samoloty i malowania, źródła, problemy) oraz panele kategorii, bibliotek, profili, lotnisk wg krajów, twórców, największych dodatków, kondycji, dysków i ostatniej aktywności – wiersze prowadzą do przefiltrowanej listy.
- Flagi krajów przy kodach ICAO; wyszukiwanie także po nazwie kraju.
- Lotniska można grupować po krajach („Wg krajów”) – zwijane grupy z przełącznikiem całego kraju.
- Nowe kafelki dodatków: tytuł na zdjęciu, szklane etykiety, kolorowa kategoria, źródło i rozmiar w stopce.
- Odświeżony, bardziej zwarty interfejs: mniejsze paski i kontrolki, wyraźna aktywna zakładka, nowy przycisk uruchamiania symulatora.
- Podkład mapy wybiera się w ustawieniach.

## 1.2.1

- Start bez ponownego czytania całej bazy: pamięć podręczna skanu wczytuje się także po aktualizacji aplikacji (nowe pola nie unieważniają jej w całości), więc czytane są tylko nowe i zmienione dodatki.
- Raport problemów korzysta z właśnie zrobionego skanu zamiast skanować drugi raz.
- Odświeżanie (przycisk, F5) sprawdza tylko zmienione dodatki; pełny skan od nowa – Shift+F5 lub Shift+klik.

## 1.2.0

- Zakres profilu: profil może zarządzać tylko wybranymi kategoriami (np. same lotniska) – samolotów i reszty wtedy nie rusza.
- Malowania przy samolocie: przy włączaniu samolotu okno z jego malowaniami (miniatury, zaznacz wszystkie/żadne), przy wyłączaniu pytanie, czy wyłączyć też malowania; domyślne zachowanie w ustawieniach (pytaj / włączaj wszystkie / nie ruszaj).
- Kafelek malowania pokazuje, do którego samolotu należy.

## 1.1.0

- Miniatury na kafelkach nie znikają już po chwili.
- Samoloty i malowania rozpoznawane po modelu lotu (`flight_model.cfg` / `engines.cfg`); malowania powiązane z samolotami, licznik malowań na kafelku i lista w szczegółach z włączaniem wszystkich naraz.
- Motyw AMOLED (czarny).
- Nowy widok szczegółów: duże zdjęcie z nazwą, pasek miniatur, duży przełącznik, kafelki parametrów, schemat „biblioteka → łącze → Community”, tagi jako żetony.
- Mapa: każde lotnisko jako osobny punkt, zaznaczanie przeciągnięciem (tryb zaznaczania albo Shift), włączanie i wyłączanie zaznaczonych, „tylko te lotniska”; zmiana podkładu i przełączanie dodatków nie resetują widoku.

## 1.0.0 – pierwsze wydanie

- Włączanie i wyłączanie dodatków MSFS 2024 i 2020 (Steam i Microsoft Store) jednym kliknięciem.
- Biblioteki dodatków na dowolnych dyskach podpinane do Community połączeniami katalogów (bez uprawnień administratora); dowiązania symboliczne dla dysków sieciowych.
- Pakiety leżące bezpośrednio w Community wyłączane przeniesieniem do folderu obok (natychmiastowo, ten sam dysk).
- Wykrywanie bibliotek z istniejących łączy (np. MSFS Addons Linker) przy pierwszym uruchomieniu.
- Kategorie: samoloty, lotniska, sceneria, malowania, narzędzia, biblioteki obiektów; własna kategoria, tagi, notatki, ulubione i blokada.
- Miniatury z ContentInfo i samolotów, galeria, warianty z aircraft.cfg, zależności z manifestu.
- Lotniska odczytywane z plików BGL scenerii, wbudowana baza 78 tys. lotnisk (OurAirports), mapa z klastrami i przełączaniem z mapy.
- Przygotowanie lotu: tylko scenerie w promieniu od startu i celu (i opcjonalnie wzdłuż trasy) oraz wybrany samolot.
- Profile z podglądem zmian, trybem dodawania, eksportem i importem; tryb lekki.
- Pakiety oficjalne (Marketplace, DLC, zawartość strumieniowana) przełączane w Content.xml z kopiami zapasowymi i ochroną przed nadpisaniem.
- Kondycja: zerwane łącza, paczki w dodatkowym folderze, duplikaty, wyłączone zależności, konflikty lotnisk, brak layout.json (odtwarzanie jak MSFSLayoutGenerator).
- Instalacja z ZIP (oraz RAR i 7z przez 7-Zip lub tar z Windows 11) i z folderów, także przeciąganiem na okno.
- Przenoszenie pakietów między dyskami z postępem, historia operacji z cofaniem, kosz zamiast trwałego usuwania.
- Aktualizacje przez redzikowski.com, polski i angielski interfejs, motyw ciemny i jasny.
