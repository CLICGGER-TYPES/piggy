# GPUI compiles HLSL with the x64 Windows SDK compiler for release builds.
$ErrorActionPreference = 'Stop'
$kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$fxc = Get-ChildItem "$kits\*\x64\fxc.exe" -File |
    Sort-Object FullName -Descending | Select-Object -First 1
if (-not $fxc) { throw "Windows SDK fxc.exe missing under $kits" }
"GPUI_FXC_PATH=$($fxc.FullName)" | Out-File $env:GITHUB_ENV -Encoding utf8 -Append
