# Paczka na flightsim.to: wersja portable (.exe) z wydania na GitHubie, obrazki i opis.
# Użycie: docs/flightsimto/make-zip.ps1 [wersja] [-Desktop]   (domyślnie plik VERSION)
# Wynik: flightsim-paczka\<wersja>\ (z -Desktop także kopia na pulpicie):
#   FSAddonToolkit-<wersja>.zip   do wysłania (exe + README.txt, bez instalatora)
#   Opis.md                       tytuł, opis, tagi i podpisy zrzutów
#   Obrazki\                      okładka i zrzuty ekranu do galerii
param([string]$Version, [switch]$Desktop)
$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..\..')
if (-not $Version) { $Version = (Get-Content (Join-Path $root 'VERSION') -Raw).Trim() }
$exe = "FSAddonToolkit_${Version}_portable.exe"
$out = Join-Path $root "flightsim-paczka\$Version"
$stage = Join-Path $env:TEMP "fsat-flightsim-$Version"
foreach ($d in $out, $stage) { Remove-Item $d -Recurse -Force -ErrorAction SilentlyContinue; New-Item -ItemType Directory -Force $d | Out-Null }

gh release download "v$Version" --repo BlackSingularities/FSaddonToolkit --pattern $exe --dir $stage --clobber
if (-not (Test-Path (Join-Path $stage $exe))) { throw "Brak $exe w wydaniu v$Version" }

$pad = ' ' * [Math]::Max(0, $exe.Length - 'README.txt'.Length)
$readme = (Get-Content (Join-Path $PSScriptRoot 'zip-README.txt') -Raw -Encoding UTF8).
  Replace('{VERSION}', $Version).Replace('{SETUP}', $exe).Replace('{PAD}', $pad) -replace "`r?`n", "`r`n"
[IO.File]::WriteAllText((Join-Path $stage 'README.txt'), $readme, (New-Object Text.UTF8Encoding $true))

$zip = Join-Path $out "FSAddonToolkit-$Version.zip"
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
Remove-Item $stage -Recurse -Force

$img = Join-Path $out 'Obrazki'
New-Item -ItemType Directory -Force $img | Out-Null
Copy-Item (Join-Path $PSScriptRoot 'FSAddonToolkit-poster-1920x1080.png') (Join-Path $img '00-okladka-1920x1080.png')
Copy-Item (Join-Path $PSScriptRoot 'FSAddonToolkit-poster-3840x2160.png') (Join-Path $img '00-okladka-3840x2160.png')
Copy-Item (Join-Path $PSScriptRoot 'screenshots\*.png') $img
Copy-Item (Join-Path $PSScriptRoot 'DESCRIPTION.md') (Join-Path $out 'Opis.md')

if ($Desktop) {
  $dst = Join-Path ([Environment]::GetFolderPath('Desktop')) "FS Addon Toolkit $Version - flightsim.to"
  Remove-Item $dst -Recurse -Force -ErrorAction SilentlyContinue
  Copy-Item $out $dst -Recurse
  Write-Host "ok $dst"
}
Write-Host "ok $out"
