param(
    $fast,
    $SkipPreBuild,
    $SkipNotebook,
    $SkipGleam,
    $ScriptDir = $PSScriptRoot
)
$ScriptDir | Set-Location
$ErrorActionPreference = "Stop"
. ../../scripts/core.ps1
. ../../lib/spiral/lib.ps1

$ResolvedScriptDir = ResolveLink $ScriptDir
$ResolvedScriptDir | Set-Location

Write-Output "spiral/apps/near_wallet/build.ps1 / ScriptDir: $ScriptDir / ResolvedScriptDir: $ResolvedScriptDir"

$projectName = "near_wallet"

if (!$SkipPreBuild -and !$SkipNotebook) {
    $livebook = @('', 'spi/' | ForEach-Object { Join-Path ($env:SPIRAL_CELLS_ROOT ? $env:SPIRAL_CELLS_ROOT : (Join-Path $ResolvedScriptDir "../cells")) "${_}run_grimoire.ps1" } | Where-Object { Test-Path $_ } | Select-Object -First 1 -OutVariable cellsRunner)[0]
    { pwsh -NoProfile -File $livebook --path "$ResolvedScriptDir/$projectName.spi" --output-path "$ResolvedScriptDir/$projectName.spi.ipynb" } | Invoke-Block -Retries 3
}

if (!$SkipGleam) {
    if (!(BuildSpiral "$projectName.spi" "$projectName.gleam" "apps/near_wallet" -Backend "Gleam")) {
        throw "GLEAM-FAILED apps/near_wallet / compile"
    }
}

if (!$fast) {
    { . $(Search-Command bun) install --frozen-lockfile } | Invoke-Block
}

$targetDir = GetTargetDir $projectName

Remove-Item ./dist -Recurse -Force -ErrorAction Ignore

New-Item -ItemType Directory -Force src | Out-Null
Copy-Item "$projectName.gleam" src/ -Force
{ gleam build } | Invoke-Block

$path = "build/dev/javascript/near_wallet/near_wallet.mjs"
$text = Get-Content $path -Raw
if (-not $text.Trim().EndsWith("main()")) {
    "$text`nmain()" | Set-Content $path
}

{ . $(Search-Command bunx) --bun esbuild --bundle --minify --loader:.wasm=file --outdir=dist $path } | Invoke-Block -OnError Continue
$distDir = "dist"
{ trunk build $($fast ? $() : '--release') $($fast ? $() : '--minify') --dist="$distDir" --public-url="./" --no-sri } | Invoke-Block -EnvironmentVariables @{ "TRUNK_TOOLS_WASM_BINDGEN" = "0.2.93" }


$path = "$distDir/index.html"
$html = Get-Content $path -Raw

$wasmFile = ($html | Select-String -Pattern "init\(.*?'\./(.*?)'.*?\);").Matches[0].Groups[1].Value
$jsFile = ($html | Select-String -Pattern "import init, \* as bindings from '\./(.*?)';").Matches[0].Groups[1].Value

(Get-Content "$distDir/$jsFile" -Raw) `
    -replace "\('.*', import.meta.url\);", "('$wasmFile', import.meta.url);" `
| Set-Content "$distDir/$jsFile"


if (!$fast) {
    { . $(Search-Command bun) test:e2e } | Invoke-Block -OnError Continue
}

Write-Output "spiral/apps/near_wallet/build.ps1 / `$targetDir = $targetDir / `$projectName: $projectName / `$env:CI:'$env:CI'"
