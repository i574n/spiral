param(
    [int] $Base = 8,
    [string] $Work = (Join-Path ([IO.Path]::GetTempPath()) "spiral-cells-scaling-$PID")
)
$ErrorActionPreference = 'Stop'
$spiral = (& { . (Join-Path $PSScriptRoot 'spiral_root.ps1'); Get-SpiralRoot })
$lib = if ($env:SPIRAL_LIB) { $env:SPIRAL_LIB } else { Join-Path $spiral 'lib/spiral' }
$package = @"
packageDir = '$(Split-Path $lib -Parent | ForEach-Object { $_ -replace '\\', '/' })'
packages = ['|core-', 'spiral-']
modules = '''
scale
'''
"@
$env:SPIRAL_CELLS_MEMO = '0'
$env:SPIRAL_CELLS_WARM = '0'
$rowsFiles = @{}
foreach ($cells in $Base, ($Base * 2), ($Base * 4)) {
    $dir = Join-Path $Work "n$cells"
    New-Item -ItemType Directory -Force $dir | Out-Null
    $source = [Text.StringBuilder]::new(":# scale static =`n    :< testing`n`n:= affine (x : i32) : i32 = x * 3i32 + 1i32`n")
    foreach ($i in 1..$cells) { [void] $source.Append("`n///> rust`n:# scale_cell_$i =`n    affine (dyn ${i}i32) |> _assert_eq $(3 * $i + 1)i32`n") }
    [IO.File]::WriteAllText((Join-Path $dir 'scale.spi'), $source.ToString())
    [IO.File]::WriteAllText((Join-Path $dir 'spiral.toml'), $package)
    $rows = Join-Path $dir 'rows.tsv'
    if (Test-Path $rows) { [IO.File]::Delete($rows) }
    $env:SPIRAL_CELLS_PHASE_ROWS = $rows
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $lines = @(& pwsh -NoProfile -NonInteractive -File (Join-Path $PSScriptRoot 'run_notebook.ps1') --gate --path (Join-Path $dir 'scale.spi') 2>&1 | ForEach-Object { "$_" })
    $total = ($lines -match '^\s*spiral-tests total \{' | Select-Object -Last 1) -replace '^.*?total ', ''
    if (-not $total) { "scaling-gate NOT-RUN cells=$cells no totals line; last: $($lines | Select-Object -Last 3)"; exit 75 }
    $passed = ($total | ConvertFrom-Json).passed
    "scaling-gate cells=$cells passed=$passed wall_s=$([math]::Round($watch.Elapsed.TotalSeconds)) rows=$((Get-Content $rows -ErrorAction Ignore).Count)"
    if ($passed -ne $cells) { 'scaling-gate NOT-RUN: not every generated cell passed, so its timings are not a baseline'; exit 75 }
    $rowsFiles[$cells] = $rows
}
$large = $Base * 4
$verdict = @(pwsh -NoProfile -NonInteractive -File (Join-Path $PSScriptRoot 'cells.ps1') scaling $Base $rowsFiles[$Base] $large $rowsFiles[$large] 2>&1 | ForEach-Object { "$_" })
$phases = @($verdict -match '^(mount|compile|build|run) (flat \d+|GROWS \d+|unmeasured)$')
$phases | ForEach-Object { "scaling-gate $_" }
if ($phases.Count -ne 4) { "scaling-gate NOT-RUN: no verdict line per phase; cells.ps1 said: $($verdict | Select-Object -Last 3)"; exit 75 }
if ($phases -match 'GROWS') { 'scaling-gate RED: a phase costs more per cell at 4n than at n'; exit 1 }
if ($phases -match '^compile unmeasured') { 'scaling-gate NOT-RUN: the compile phase has no timing'; exit 75 }
'scaling-gate GREEN'
