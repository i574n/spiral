param(
    [string]$OutDir = (Join-Path ([IO.Path]::GetTempPath()) 'spiral-stage-fuzz-tokens'),
    [int[]]$Sizes = @(8, 16, 24, 32, 40),
    [int]$RoundSeeds = 500,
    [uint64]$FirstSeed = 1,
    [int]$Programs = 100000,
    [datetime]$Until = (Get-Date).AddHours(3),
    [string]$ReproDir = '',
    [ValidateSet('lexed', 'guard', 'flat')][string]$Module = 'lexed',
    [string]$Oracle = ''
)
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
$dotnet = Resolve-SpiralDotnet
$dll = Get-SpiralCompilerDll 'single-flight'
$bin = Split-Path $dll
$tools = Get-SpiralNativeTools
$libDir = (Resolve-Path (Join-Path $BundleRoot '../../lib')).Path -replace '\\', '/'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
if (-not $ReproDir) { $ReproDir = Join-Path $OutDir 'repros' }
if (-not $Oracle) { $Oracle = "$Module-dump.fsx" }
$exeSuffix = if ($IsWindows) { '.exe' } else { '' }
New-Item -ItemType Directory -Force $OutDir, $ReproDir | Out-Null
$identity = Get-Content (Join-Path $bin 'build-identity.json') -Raw | ConvertFrom-Json
"stage-fuzz-tokens ($Module, oracle $Oracle): compiler sourceSha16 $($identity.sourceSha16); sizes $($Sizes -join ','); $RoundSeeds programs per round; target $Programs; until $($Until.ToString('yyyy-MM-dd HH:mm'))"

$spi = Join-Path $BundleRoot 'spi'
$proj = Join-Path $spi 'package.spiproj'
$projText = [IO.File]::ReadAllText($proj)
$drivers = @{
    fuzz_round = @(
        ":< sm'_operators", '', ':= main () : i32 =',
        '    := root = ?= env::try_get_environment_variable "FUZZ_ROOT" ?| Some x => x | None => "."',
        '    := lib = ?= env::try_get_environment_variable "FUZZ_LIB" ?| Some x => x | None => "."',
        '    := size = env::number_or "FUZZ_SIZE" 8i32',
        '    := first = env::number_or "FUZZ_FIRST" 1u64',
        '    := count = env::number_or "FUZZ_COUNT" 1i32',
        '    fuzz_sweep::write_sweep root (fuzz_sweep::sweep lib size first count)')
    stage_round = @(
        ":< sm'_operators", '', ':= main () : i32 =',
        '    := list = ?= env::try_get_environment_variable "STAGE_LIST" ?| Some x => x | None => "list.txt"',
        '    := out = ?= env::try_get_environment_variable "STAGE_OUT" ?| Some x => x | None => "rows.tsv"',
        $(if ($Module -eq 'flat') { '    := root = ?= env::try_get_environment_variable "STAGE_ROOT" ?| Some x => x | None => "."' + "`n" + '    := n = flat_build::dump_flat root list out' } else { "    := n = $($Module)::dump list out" }),
        '    0')
}
$exes = @{}
$clock = [Diagnostics.Stopwatch]::StartNew()
function Step([string]$what) { "step $([int]$clock.Elapsed.TotalSeconds)s $(Get-Date -Format HH:mm:ss) $what" }
foreach ($name in $drivers.Keys) {
    Step "driver ${name}: compile to Rust"
    $source = Join-Path $spi "$name.spi"
    [IO.File]::WriteAllText($source, ($drivers[$name] -join "`n") + "`n")
    try {
        [IO.File]::WriteAllText($proj, $projText.TrimEnd("`n") + "`n    $name`n")
        $rs = Join-Path $OutDir "$name.rs"
        Push-Location $spi
        $build = @(& $dotnet $dll --backend Rust "$name.spi" $rs 2>&1 | ForEach-Object { "$_" })
        $buildRc = $LASTEXITCODE
        Pop-Location
    } finally {
        [IO.File]::WriteAllText($proj, $projText)
        Remove-Item $source -ErrorAction Ignore
    }
    if ($buildRc -ne 0) { $build | Where-Object { $_ -match '\.spi:\d+:\d+:' } | Select-Object -First 8; throw "stage-fuzz-tokens: the $name driver did not compile (rc $buildRc)" }
    $exe = Join-Path $OutDir "$name$exeSuffix"
    & $tools.Rustc -O --edition 2021 -o $exe $rs 2>&1 | Out-Null
    if (-not (Test-Path $exe)) { throw "stage-fuzz-tokens: rustc did not build the $name driver" }
    $exes[$name] = $exe
    Step "driver ${name}: built"
}

$deps = @(Get-ChildItem $bin -Filter '*.dll' | Where-Object { $_.Name -match '^(FSharp\.Control\.AsyncSeq|FParsec|Hopac)' } | ForEach-Object { "#r `"$($_.FullName -replace '\\', '/')`"" })
$loader = Join-Path $OutDir 'stage-oracle.fsx'
$oracleSource = (Join-Path $PSScriptRoot "self-hosted-oracles/$Oracle") -replace '\\', '/'
[IO.File]::WriteAllText($loader, (($deps + "#r `"$((Join-Path $bin 'SpiralCompilerCore.dll') -replace '\\', '/')`"" + "#load `"$oracleSource`"") -join "`n") + "`n")

function Read-Rows([string]$path) {
    $h = @{}
    if ($Module -eq 'flat') {
        foreach ($l in [IO.File]::ReadAllLines($path)) { $p = $l -split "`t", 2; $h[$p[0]] = "$($h[$p[0]])$($p[1])`n" }
        return $h
    }
    foreach ($l in [IO.File]::ReadAllLines($path)) { $p = $l -split "`t", 3; if ($p.Count -eq 3) { $h["$($p[0])`t$($p[1])"] = $p[2] } }
    $h
}

$totals = @{ programs = 0; rows = 0; same = 0; differ = 0; missing = 0; extra = 0; programsDiffering = 0; oracleExceptions = 0 }
$seed = $FirstSeed
$round = 0
while ((Get-Date) -lt $Until -and $totals.programs -lt $Programs) {
    $round++
    $size = $Sizes[($round - 1) % $Sizes.Count]
    $roundDir = Join-Path $OutDir "round$round"
    New-Item -ItemType Directory -Force $roundDir | Out-Null
    $env:FUZZ_ROOT = $roundDir -replace '\\', '/'; $env:FUZZ_LIB = $libDir; $env:FUZZ_SIZE = "$size"; $env:FUZZ_FIRST = "$seed"; $env:FUZZ_COUNT = "$RoundSeeds"
    Step "round ${round}: generate $RoundSeeds programs (size $size)"
    & $exes.fuzz_round | Out-Null
    $files = @(Get-ChildItem $roundDir -Directory | Sort-Object { [uint64]($_.Name -replace '^seed', '') } | ForEach-Object { Join-Path $_.FullName 'main.spi' } | Where-Object { Test-Path $_ } | ForEach-Object { $_ -replace '\\', '/' })
    $list = Join-Path $roundDir 'list.txt'
    $listed = if ($Module -eq 'flat') { $files | ForEach-Object { [IO.Path]::GetRelativePath($roundDir, $_) -replace '\\', '/' } } else { $files }
    [IO.File]::WriteAllText($list, ($listed -join "`n") + "`n")
    $oracleOut = Join-Path $roundDir 'oracle.tsv'
    Step "round ${round}: F# oracle over $($files.Count) programs"
    $env:FLAT_ROOT = $roundDir -replace '\\', '/'; $env:FLAT_OUT = $oracleOut -replace '\\', '/'
    $oracleArguments = if ($Module -eq 'flat') { @() } else { @($oracleOut, "@$list") }
    $oracleLog = @(& $dotnet fsi --quiet $loader @oracleArguments 2>&1 | ForEach-Object { "$_" })
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $oracleOut)) { Step "round ${round}: oracle exit $LASTEXITCODE, oracle.tsv present $(Test-Path $oracleOut)"; $oracleLog | Select-Object -Last 5 | ForEach-Object { "    | $_" } }
    $env:STAGE_ROOT = $roundDir -replace '\\', '/'; $env:STAGE_LIST = $list -replace '\\', '/'; $env:STAGE_OUT = (Join-Path $roundDir 'spiral.tsv') -replace '\\', '/'
    Step "round ${round}: Spiral stage"
    & $exes.stage_round | Out-Null
    Step "round ${round}: compare"
    $want = Read-Rows $oracleOut
    $got = Read-Rows (Join-Path $roundDir 'spiral.tsv')
    $bad = @{}
    foreach ($k in $want.Keys) {
        if ($want[$k] -like 'EXCEPTION*' -or ($Module -eq 'flat' -and $want[$k] -match '(?m)^-\tdump-error\t')) { $totals.oracleExceptions++; continue }
        if (-not $got.ContainsKey($k)) { $totals.missing++; $bad[($k -split "`t")[0]] = $k }
        elseif ($got[$k] -ceq $want[$k]) { $totals.same++ }
        else { $totals.differ++; $bad[($k -split "`t")[0]] = $k }
    }
    foreach ($k in $got.Keys) { if (-not $want.ContainsKey($k)) { $totals.extra++; $bad[($k -split "`t")[0]] = $k } }
    foreach ($index in $bad.Keys) {
        $file = if ($Module -eq 'flat') { Join-Path $roundDir $index } else { $files[[int]$index] }
        $dest = Join-Path $ReproDir ("seed$(Split-Path (Split-Path $file) -Leaf)-round$round")
        New-Item -ItemType Directory -Force $dest | Out-Null
        Copy-Item $file (Join-Path $dest 'main.spi')
        $k = $bad[$index]
        [IO.File]::WriteAllText((Join-Path $dest 'rows.txt'), "first differing row $($k -replace "`t", ' ')`nfsharp $($want[$k])`nspiral $($got[$k])`n")
    }
    $totals.programs += $files.Count
    $totals.rows += $want.Count
    $totals.programsDiffering += $bad.Count
    "round $round size $size seeds $seed-$($seed + [uint64]$RoundSeeds - 1): programs $($files.Count), rows $($want.Count), programs differing $($bad.Count)"
    Remove-Item -LiteralPath $roundDir -Recurse -Force
    $seed += [uint64]$RoundSeeds
}
"stage-fuzz-tokens totals: programs $($totals.programs), rows $($totals.rows), same $($totals.same), differ $($totals.differ), missing $($totals.missing), extra $($totals.extra), programs differing $($totals.programsDiffering), oracle exceptions $($totals.oracleExceptions)"
if ($totals.rows -eq 0) { 'stage-fuzz-tokens: the oracle produced 0 rows, so nothing was compared'; exit 2 }
if ($totals.programsDiffering -gt 0) { exit 1 }
