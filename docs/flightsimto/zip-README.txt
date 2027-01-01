FS Addon Toolkit {VERSION}
Community add-on manager for Microsoft Flight Simulator 2024 and 2020
Design and development: redzikowski.com

==============================================================================
 WHAT'S INSIDE
==============================================================================

  {SETUP}   the program (portable, no installation)
  README.txt{PAD}   this file

FS Addon Toolkit is a standalone Windows program.
Do NOT put it in your Community folder.

==============================================================================
 1. INSTALLATION
==============================================================================

Requirements: Windows 10 or 11 (64-bit), MSFS 2024 and/or 2020
(Steam or Microsoft Store), and WebView2. WebView2 is built into
Windows 11 and comes with Edge on most Windows 10 PCs; if the program
does not start, install it from
https://developer.microsoft.com/microsoft-edge/webview2/

There is no installer. The ZIP contains a single program file.

1. Extract {SETUP} to any folder you like, for example
   C:\Tools\FS Addon Toolkit (NOT the Community folder), and run it.
   If Windows SmartScreen warns about the file: More info -> Run anyway.
   No administrator rights are needed.
2. Start FS Addon Toolkit. Your simulator is detected automatically
   from UserCfg.opt.
3. In Settings, add the folders where you keep your add-ons as
   libraries. Links that already exist in Community (for example from
   MSFS Addons Linker) are picked up and offered automatically.
4. Switch add-ons on and off, then launch the sim straight from the
   toolkit.

==============================================================================
 NEW IN {VERSION}
==============================================================================

- The map now shows airports without an ICAO code too: private
  airfields, helipads and custom airports.
- Official handcrafted airports from your MSFS 2024 edition and from
  World Updates 1-23 appear on the map in blue.
- Health: individual findings can be ignored and restored later.
These improvements were contributed by Byron Swart (OzoneFly). Thank you!

==============================================================================
 2. HOW IT WORKS
==============================================================================

Your add-ons stay where they are, on any local drive. Enabling an add-on
creates a directory junction in Community that points to its folder.
Disabling it removes only that link: your files are never copied,
modified or deleted. Junctions do not need administrator rights.

Changes are blocked while the simulator is running, because MSFS reads
Community only at startup. Every batch of changes can be undone from
History or with Ctrl+Z.

==============================================================================
 3. UPDATES - YOU ONLY DOWNLOAD ONCE
==============================================================================

- The toolkit checks for a new version at startup. It shows what's new
  and replaces its own .exe with the new version in the same folder.
- You can also check by hand: Settings -> Check for updates.
- Your settings, profiles and history stay where they are
  (%APPDATA%\com.blacksingularities.fsaddontoolkit).
- New versions are also posted on flightsim.to.

==============================================================================
 4. UNINSTALLING
==============================================================================

Just delete the .exe. Settings, profiles and history are kept in
%APPDATA%\com.blacksingularities.fsaddontoolkit - delete that folder too
if you want to remove everything.
Links already created in Community stay in place and keep working.
To remove them first, disable the add-ons in the toolkit (or use
Light mode / an empty profile) before deleting the program.

==============================================================================
 5. FOR SUPPORTERS: ACTIVATION WITH A CODE FROM AN E-MAIL
==============================================================================

The program is made for the people who support it. Anyone can download it,
but it cannot be activated without a code sent by e-mail. Access is for
people who have supported the project:

  https://buycoffee.to/adamredzikowski
  https://paypal.me/AdamRedzikowski

Put your e-mail address in the message, or send it to
kontakt@redzikowski.com. One access works in LiDAR Terrain Manager,
OpenTakeoff, FS Addon Toolkit and FS Opendata Scenery.

==============================================================================
 6. FEEDBACK
==============================================================================

Bug reports and ideas: comments on flightsim.to, the "Report a problem
or suggest a feature" form in Settings.

  Website:     https://redzikowski.com/portfolio/fsaddontoolkit

Microsoft Flight Simulator is a trademark of Microsoft Corporation.
FS Addon Toolkit is an independent project and is not affiliated with
Microsoft or Asobo Studio. Airport database: OurAirports (public domain).


==============================================================================
 PO POLSKU
==============================================================================

Bez instalatora: wypakuj {SETUP} do dowolnego folderu (nie do Community)
i uruchom. Gdy SmartScreen ostrzega: "Więcej informacji -> Uruchom mimo
to". Uprawnienia administratora nie są potrzebne.

W Ustawieniach dodaj foldery z dodatkami jako biblioteki. Włączenie dodatku
tworzy w Community łącze (junction) do jego folderu, wyłączenie usuwa tylko
łącze - pliki nigdy nie są kopiowane ani kasowane. Nie wrzucaj programu do
folderu Community.

Dla wspierających: aplikację może pobrać każdy, ale bez kodu z maila nie da się jej
aktywować. Dostęp dostają osoby, które wsparły projekt (buycoffee.to/adamredzikowski
albo paypal.me/AdamRedzikowski). Adres e-mail wpisz w wiadomości przy wsparciu albo
wyślij na kontakt@redzikowski.com.

Aktualizacje: program sam sprawdza nowe wersje i podmienia swój plik .exe
na nowy - ustawienia, profile i historia zostają. Pobierasz tylko raz.
Odinstalowanie: wystarczy usunąć plik .exe.
Interfejs jest dostępny po polsku i po angielsku (Ustawienia).
