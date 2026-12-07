param([switch] $Test)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$cells = (Resolve-Path (Join-Path $here '../..')).Path
$version = '1.20.4'
$homeDir = $env:USERPROFILE ?? $env:HOME
$scoopErlang = Join-Path $homeDir 'scoop/apps/erlang/current/bin'
$sep = [IO.Path]::PathSeparator
if (Test-Path $scoopErlang) { $env:PATH = "$scoopErlang$sep$env:PATH" }
$otp = erl -noshell -eval 'io:format("~s", [erlang:system_info(otp_release)]), halt().'
if ($LASTEXITCODE) { throw 'setup.ps1 / Erlang is needed first' }
$elixir = Join-Path $here ".elixir/$version-otp-$otp"
if (-not (Test-Path (Join-Path $elixir 'bin/elixir'))) {
    $name = "elixir-otp-$otp.zip"
    $url = "https://github.com/elixir-lang/elixir/releases/download/v$version/$name"
    $zip = Join-Path $here ".elixir/$name"
    New-Item -ItemType Directory -Force $elixir | Out-Null
    Invoke-WebRequest $url -OutFile $zip
    $published = [Text.Encoding]::UTF8.GetString((Invoke-WebRequest "$url.sha256sum").Content) -replace '\s.*', ''
    if ((Get-FileHash $zip).Hash -ne $published) { throw "setup.ps1 / $name does not match its published checksum" }
    Expand-Archive $zip $elixir -Force
    if (-not $IsWindows) { chmod +x (Get-ChildItem (Join-Path $elixir 'bin')).FullName }
    Remove-Item $zip
}
$env:PATH = "$(Join-Path $elixir 'bin')$sep$env:PATH"
$env:MIX_HOME = Join-Path $here '.mix'
$env:HEX_HOME = Join-Path $here '.hex'
& (Join-Path $cells 'spi/cells.ps1') build
if ($LASTEXITCODE) { throw 'setup.ps1 / Cells did not build' }
. (Join-Path (& { . (Join-Path $cells 'spi/spiral_root.ps1'); Get-SpiralRoot }) 'apps/compiler/scripts/env.ps1')
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
$mix = $IsWindows ? 'mix.bat' : 'mix'
Push-Location $here
try {
    New-Item -ItemType Directory -Force 'src' | Out-Null
    & (Resolve-SpiralDotnet) ($env:SPIRAL_COMPILER_DLL ?? (Get-SpiralCompilerDll 'single-flight')) --backend Gleam spi/livebook_main.spi src/spiral_livebook.gleam
    if ($LASTEXITCODE) { throw 'setup.ps1 / the addon did not compile' }
    gleam build
    if ($LASTEXITCODE) { throw 'setup.ps1 / gleam build failed' }
    & $mix local.hex --force --if-missing
    & $mix deps.get
    & $mix compile
    if ($LASTEXITCODE) { throw 'setup.ps1 / mix compile failed' }
    if ($Test) { & $mix test; if ($LASTEXITCODE) { throw 'setup.ps1 / the Livebook test failed' } }
} finally { Pop-Location }