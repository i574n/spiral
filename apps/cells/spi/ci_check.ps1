param(
    [string] $Match = '.',
    [string] $Out = (Join-Path ($env:SPIRAL_BIN_CACHE_DIR ?? (Join-Path $env:LOCALAPPDATA 'spiral-bin')) "runs/cells-gate-ci-$(Get-Date -Format 'yyyyMMdd-HHmmss')"),
    [int] $PathsPerRun = 20,
    [string[]] $Roots = @('lib/spiral')
)
$ErrorActionPreference = 'Stop'
$spiral = (Resolve-Path (Join-Path $PSScriptRoot '../../..')).Path
$Roots = @($Roots | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
$Paths = @(git -C $spiral ls-files -- ($Roots | ForEach-Object { "$_/*.spi" }) |
        ForEach-Object { Join-Path $spiral $_ } |
        Where-Object { (Split-Path $_ -Leaf) -match $Match -and (Select-String -LiteralPath $_ -Pattern '^(test|:#) ' -Quiet) })
if (-not $Paths) { throw "no lib .spi with test blocks matches $Match" }
New-Item -ItemType Directory -Force $Out | Out-Null
$env:SPIRAL_CELLS_MEMO = '0'
$env:SPIRAL_LIB = Join-Path $spiral 'lib/spiral'
$summary = [Collections.Generic.List[string]]::new()
$summary.Add("file`tdiscovered`texecuted`tpassed`tfailed`tfailed_targets")
$watch = [Diagnostics.Stopwatch]::StartNew()
Push-Location (Join-Path $spiral 'apps/cells')
try {
    for ($at = 0; $at -lt $Paths.Count; $at += $PathsPerRun) {
        $chunk = @($Paths[$at..([Math]::Min($at + $PathsPerRun, $Paths.Count) - 1)])
        $notebookArgs = @('--gate', '--metrics', (Join-Path $Out "metrics-$at")) + ($chunk | ForEach-Object { '--path'; $_ })
        $lines = @(& pwsh -NoProfile -File (Join-Path $PSScriptRoot 'run_notebook.ps1') @notebookArgs 2>&1 | ForEach-Object { "$_" })
        $mixExit = $LASTEXITCODE
        [IO.File]::AppendAllLines((Join-Path $Out 'gate.log'), [string[]]$lines)
        $reports = @($lines -match '^spiral-tests file \{.*\}\s*$' | ForEach-Object { ($_ -replace '^spiral-tests file ', '') | ConvertFrom-Json })
        $crashed = $mixExit -ne 0 -and -not ($reports | Where-Object { $_.failed -gt 0 })
        foreach ($report in $reports) {
            $failedTargets = ($report.failed_targets.PSObject.Properties | ForEach-Object { "$($_.Name)=$($_.Value -join '+')" }) -join ';'
            $summary.Add("$($report.file)`t$($report.discovered)`t$($report.executed)`t$($report.passed)`t$($report.failed)`t$failedTargets")
        }
        if ($reports.Count -lt $chunk.Count -or $crashed) {
            $summary.Add("paths $at..$($at + $chunk.Count - 1)`t$($chunk.Count)`t0`t0`t$([Math]::Max(1, $chunk.Count - $reports.Count))`trun_notebook.ps1 exit $mixExit with $($reports.Count) of $($chunk.Count) reports, last lines below and in gate.log")
            $lines | Select-Object -Last 30 | ForEach-Object { "  $_" }
        }
    }
} finally {
    Pop-Location
    $env:SPIRAL_CELLS_MEMO = $null
    $env:SPIRAL_LIB = $null
}
[IO.File]::WriteAllText((Join-Path $Out 'cells-gate.tsv'), (($summary -join "`n") + "`n"))
$gleam = @(Get-ChildItem (Join-Path $spiral 'apps/cells/src/spiral_cells') -Filter *.gleam -ErrorAction SilentlyContinue)
if ($gleam.Count) {
    $texts = $gleam | ForEach-Object { [IO.File]::ReadAllText($_.FullName) }
    $count = { param($re) ($texts | ForEach-Object { [regex]::Matches($_, $re, 'Multiline').Count } | Measure-Object -Sum).Sum }
    $largest = ($gleam | ForEach-Object { [IO.File]::ReadAllLines($_.FullName).Count } | Measure-Object -Maximum).Maximum
    $dial = [ordered]@{ modules = $gleam.Count; largest_lines = $largest; pub_fn = (& $count '^pub fn '); private_fn = (& $count '^fn '); opaque = (& $count '^pub opaque type '); coerce = (& $count 'erlang_term_coerce\('); dynamic = (& $count '\bDynamic\b') }
    [IO.File]::WriteAllText((Join-Path $Out 'gleam-dial.tsv'), (($dial.Keys -join "`t") + "`n" + ($dial.Values -join "`t") + "`n"))
    "gleam dial: " + (($dial.GetEnumerator() | ForEach-Object { "$($_.Key) $($_.Value)" }) -join ', ')
}
$executed = 0
$failed = 0
$red = [Collections.Generic.List[string]]::new()
foreach ($row in $summary | Select-Object -Skip 1) {
    $cells = $row -split "`t"
    $executed += [int]$cells[2]
    if ([int]$cells[4] -gt 0) { $failed += [int]$cells[4]; $red.Add("  $($cells[0]): $($cells[5])") }
}
"cells gate: $($Paths.Count) files, $($summary.Count - 1) reports, $executed tests executed, $failed failed in $([int]$watch.Elapsed.TotalSeconds) s; artifact folder $Out (cells-gate.tsv, metrics-*/, gate.log)"
if ($executed -eq 0) { throw "cells gate is VOID: $($Paths.Count) lib files with test blocks, but no test executed (see the mix output above and gate.log)" }
if ($failed -gt 0) {
    $red
    throw "cells gate is RED: $failed of $executed executed tests failed (test=targets per file above; details in cells-gate.tsv and metrics-*/tests.tsv)"
}
