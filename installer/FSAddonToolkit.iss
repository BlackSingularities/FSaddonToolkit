; Instalator FS Addon Toolkit (Inno Setup). Zastępuje instalator NSIS z Tauri, który antywirusy
; (Avast, AVG, Sophos) brały za złośliwy – sam program był czysty.
;   ISCC /DAppVersion=1.2.3 /DExe=<ścieżka fs-addon-toolkit.exe> /DOut=<folder> installer\FSAddonToolkit.iss

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef Exe
  #define Exe "..\src-tauri\target\release\fs-addon-toolkit.exe"
#endif
#ifndef Out
  #define Out "..\dist"
#endif

[Setup]
AppId={{5D0B7C14-93E2-4F1A-8A6D-2C71E4B9F036}
AppName=FS Addon Toolkit
AppVersion={#AppVersion}
AppVerName=FS Addon Toolkit {#AppVersion}
AppPublisher=Adam Rędzikowski
AppPublisherURL=https://redzikowski.com
AppSupportURL=https://redzikowski.com/portfolio/fsaddontoolkit
AppUpdatesURL=https://redzikowski.com/portfolio/fsaddontoolkit
DefaultDirName={code:DefaultDir}
DisableProgramGroupPage=yes
DisableDirPage=auto
UsePreviousAppDir=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#Out}
OutputBaseFilename=FSAddonToolkit_{#AppVersion}_x64-setup
SetupIconFile=..\src-tauri\icons\icon.ico
UninstallDisplayIcon={app}\fs-addon-toolkit.exe
UninstallDisplayName=FS Addon Toolkit
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
ShowLanguageDialog=no
VersionInfoVersion={#AppVersion}
VersionInfoProductName=FS Addon Toolkit
VersionInfoDescription=FS Addon Toolkit Setup

[Languages]
; Pierwszy jest domyślny; polski tylko na polskim Windowsie.
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"

[CustomMessages]
en.NoWebView=FS Addon Toolkit needs Microsoft Edge WebView2, which was not found on this computer.%n%nOpen Microsoft's download page?
pl.NoWebView=FS Addon Toolkit wymaga Microsoft Edge WebView2, którego nie ma na tym komputerze.%n%nOtworzyć stronę pobierania Microsoftu?

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#Exe}"; DestDir: "{app}"; DestName: "fs-addon-toolkit.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\FS Addon Toolkit"; Filename: "{app}\fs-addon-toolkit.exe"
Name: "{autodesktop}\FS Addon Toolkit"; Filename: "{app}\fs-addon-toolkit.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\fs-addon-toolkit.exe"; Description: "{cm:LaunchProgram,FS Addon Toolkit}"; Flags: nowait postinstall skipifsilent

[Code]
const
  OldKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\FS Addon Toolkit';
  WebViewKey = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

// Folder wersji do 1.8.1 (instalator NSIS); w rejestrze ścieżka jest w cudzysłowie.
function OldDir(Root: Integer): String;
begin
  Result := '';
  if RegQueryStringValue(Root, OldKey, 'InstallLocation', Result) then
    Result := RemoveBackslashUnlessRoot(RemoveQuotes(Result));
  if (Result <> '') and not FileExists(AddBackslash(Result) + 'fs-addon-toolkit.exe') then
    Result := '';
end;

// Aktualizacja ze starego instalatora trafia do tego samego folderu.
function DefaultDir(Param: String): String;
begin
  Result := OldDir(HKLM64);
  if Result = '' then
    Result := OldDir(HKLM32);
  if Result = '' then
    Result := ExpandConstant('{autopf}\FS Addon Toolkit');
end;

// Stary deinstalator usunąłby nowy program, więc po instalacji w tym samym folderze znika razem z wpisem.
procedure RemoveOld(Root: Integer);
var
  App: String;
begin
  App := ExpandConstant('{app}');
  if CompareText(OldDir(Root), App) = 0 then
  begin
    DeleteFile(AddBackslash(App) + 'uninstall.exe');
    RegDeleteKeyIncludingSubkeys(Root, OldKey);
  end;
end;

function HasWebView(): Boolean;
var
  V: String;
begin
  Result := (RegQueryStringValue(HKLM32, 'SOFTWARE\' + WebViewKey, 'pv', V) or
             RegQueryStringValue(HKCU, 'Software\' + WebViewKey, 'pv', V)) and
            (V <> '') and (V <> '0.0.0.0');
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := (PageID = wpSelectDir) and ((OldDir(HKLM64) <> '') or (OldDir(HKLM32) <> ''));
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
begin
  if CurStep = ssPostInstall then
  begin
    RemoveOld(HKLM64);
    RemoveOld(HKLM32);
    if not WizardSilent() and not HasWebView() then
      if MsgBox(CustomMessage('NoWebView'), mbConfirmation, MB_YESNO) = IDYES then
        ShellExecAsOriginalUser('open', 'https://developer.microsoft.com/microsoft-edge/webview2/', '', '', SW_SHOWNORMAL, ewNoWait, Code);
  end;
end;
