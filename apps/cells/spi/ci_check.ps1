param(
    [string] $Match = '.',
    [string] $Out = (Join-Path ($env:SPIRAL_BIN_CACHE_DIR ?? (Join-Path $env:LOCALAPPDATA 'spiral-bin')) "runs/cells-gate-ci-$(Get-Date -Format 'yyyyMMdd-HHmmss')"),
    [int] $PathsPerRun = 20,
    [string[]] $Roots = @('lib/spiral')
)
$ErrorActionPreference = 'Stop'
trap {
    $_ | Out-String
    $where = $env:GITHUB_HEAD_REF, $env:GITHUB_REF_NAME | Where-Object { $_ } | Select-Object -First 1
    "cells: branch=$where; stage=setup; tests passed 0 of unknown (not run); next: fix the setup error above"
    exit 75
}
$spiral = (& { . (Join-Path $PSScriptRoot 'spiral_root.ps1'); Get-SpiralRoot })
$Roots = @($Roots | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
$cellsHome = Split-Path $PSScriptRoot; $cellsRepo = Split-Path (Split-Path $cellsHome)
$Paths = @($Roots | ForEach-Object { Get-ChildItem ((Test-Path (Join-Path $spiral $_)) ? (Join-Path $spiral $_) : (Join-Path $cellsRepo $_)) -Recurse -File -Filter *.spi } | ForEach-Object FullName | Sort-Object |
        Where-Object { $_ -notmatch '[\\/](target|node_modules|deps|dist|build|_build)[\\/]' } |
        Where-Object { (Split-Path $_ -Leaf) -match $Match -and (Select-String -LiteralPath $_ -Pattern '^(test|:#) ' -Quiet) })
if (-not $Paths) { throw "no lib .spi with test blocks matches $Match" }
New-Item -ItemType Directory -Force $Out | Out-Null
$env:SPIRAL_CELLS_MEMO = '0'
$env:SPIRAL_LIB = Join-Path $spiral 'lib/spiral'
$summary = [Collections.Generic.List[string]]::new()
$summary.Add("file`tdiscovered`texecuted`tpassed`tfailed`tfailed_targets")
$watch = [Diagnostics.Stopwatch]::StartNew()
Push-Location $cellsHome
try {
    for ($at = 0; $at -lt $Paths.Count; $at += $PathsPerRun) {
        $chunk = @($Paths[$at..([Math]::Min($at + $PathsPerRun, $Paths.Count) - 1)])
        $notebookArgs = @('--gate', '--metrics', (Join-Path $Out "metrics-$at")) + ($chunk | ForEach-Object { '--path'; $_ })
        $lines = @(& pwsh -NoProfile -File (Join-Path $PSScriptRoot 'run_notebook.ps1') @notebookArgs *>&1 | ForEach-Object { "$_" })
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
$gleam = @(Get-ChildItem (Join-Path $cellsHome 'src/spiral_cells') -Filter *.gleam -ErrorAction SilentlyContinue)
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
$redRows = [Collections.Generic.List[string[]]]::new()
foreach ($row in $summary | Select-Object -Skip 1) {
    $cells = $row -split "`t"
    $executed += [int]$cells[2]
    if ([int]$cells[4] -gt 0) { $failed += [int]$cells[4]; $red.Add("  $($cells[0]): $($cells[5])"); $redRows.Add($cells) }
}
$branch = $env:GITHUB_HEAD_REF, $env:GITHUB_REF_NAME | Where-Object { $_ } | Select-Object -First 1
if (-not $branch) { $branch = "$(git -C $spiral rev-parse --abbrev-ref HEAD 2>$null)" }
$stage = if ($executed -eq 0) { 'compile' } elseif ($failed -gt 0) { 'run' } else { 'done' }
$next = if ($executed -eq 0) { 'make the Cells domain compile (first ETY- or TracedError line in gate.log)' } elseif ($failed -gt 0) { "$(Split-Path $redRows[0][0] -Leaf) $($redRows[0][5])" } else { 'none' }
$passed = if ($executed -eq 0) { '0 of unknown (not run)' } else { "$($executed - $failed) of $executed executed" }
"cells gate: $($Paths.Count) files, $($summary.Count - 1) reports, $executed tests executed, $failed failed in $([int]$watch.Elapsed.TotalSeconds) s; artifact folder $Out (cells-gate.tsv, metrics-*/, gate.log)"
if ($executed -eq 0) {
    "cells gate is VOID: $($Paths.Count) lib files with test blocks, but no test executed (see the output above and gate.log)"
} elseif ($failed -gt 0) {
    $red
    "cells gate is RED: $failed of $executed executed tests failed (test=targets per file above; details in cells-gate.tsv and metrics-*/tests.tsv)"
}
"cells: branch=$branch; stage=$stage; tests passed $passed, red files $($redRows.Count) of $($Paths.Count); next: $next"
exit $(if ($executed -eq 0) { 75 } elseif ($failed -gt 0) { 1 } else { 0 })
