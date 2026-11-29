param([string]$Real = '')
$ErrorActionPreference = 'Stop'
. $PSScriptRoot/env.ps1
if (-not $IsWindows) { 'gleam-bigstack: not needed here (the main thread already has an 8 MB stack)'; exit 0 }
if (-not $Real) { $Real = Join-Path $HOME 'scoop/apps/gleam/current/gleam.exe' }
if (-not (Test-Path -LiteralPath $Real)) { throw "gleam-bigstack: no gleam at $Real" }
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$vs = & $vswhere -latest -products * -property installationPath
$editbin = Get-ChildItem (Join-Path $vs 'VC/Tools/MSVC') -Recurse -Filter editbin.exe -ErrorAction Ignore | Where-Object FullName -match 'Hostx64\\x64' | Select-Object -First 1 -ExpandProperty FullName
if (-not $editbin) { throw 'gleam-bigstack: editbin.exe not found (needs the Visual Studio C++ tools)' }
$dir = Join-Path (Get-SpiralCacheDir) 'toolchains/gleam-bigstack'
New-Item -ItemType Directory -Force $dir | Out-Null
$out = Join-Path $dir 'gleam.exe'
$tmp = "$out.new.exe"
Copy-Item -LiteralPath $Real $tmp -Force
$null = & $editbin /NOLOGO /STACK:268435456 $tmp
if ($LASTEXITCODE -ne 0) { throw "gleam-bigstack: editbin exit $LASTEXITCODE" }
$want = (& $Real --version) -join ''
$got = (& $tmp --version) -join ''
if ($got -ne $want) { throw "gleam-bigstack: the patched copy reports '$got' but the real gleam reports '$want'" }
Move-Item -LiteralPath $tmp $out -Force
"gleam-bigstack: $out ($got, 256 MB main-thread stack reserve)"
