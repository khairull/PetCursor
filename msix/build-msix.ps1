param(
    [string]$OutMsix = "$PSScriptRoot\..\CatCursor-Store-x64.msix"
)
$ErrorActionPreference = "Stop"

$stage = Join-Path $PSScriptRoot "stage"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path (Join-Path $stage "Assets") | Out-Null

$exe = Join-Path $PSScriptRoot "..\target-out\release\cat-app.exe"
if (!(Test-Path $exe)) { throw "cat-app.exe not found at $exe. Run release build first." }

Copy-Item $exe (Join-Path $stage "Cat Cursor.exe") -Force
Copy-Item (Join-Path $PSScriptRoot "AppxManifest.xml") (Join-Path $stage "AppxManifest.xml") -Force
Copy-Item (Join-Path $PSScriptRoot "Assets\*.png") (Join-Path $stage "Assets\") -Force

$makeappx = Get-Command makeappx.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (!$makeappx) {
    $makeappx = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin" -Filter "makeappx.exe" -Recurse -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -match '\\x64\\' } |
        Select-Object -Last 1 -ExpandProperty FullName
}
if (!$makeappx) { throw "makeappx.exe not found in Windows 10/11 SDK." }

& $makeappx pack /o /d $stage /p $OutMsix
if ($LASTEXITCODE -ne 0) { throw "makeappx failed with exit code $LASTEXITCODE" }
Get-Item $OutMsix | Select-Object Name, Length
