param(
    [string] $Lib,
    [string[]] $Files = @(),
    [string] $Out = (Join-Path $env:LOCALAPPDATA "spiral-bin\runs\testblocks-$(Get-Date -Format yyyyMMdd-HHmmss)"),
    [string[]] $Reports = @(),
    [ValidateSet('process', 'daemon')] [string] $Compiler = 'daemon'
)
$ErrorActionPreference = 'Stop'
$Files = @($Files | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
New-Item -ItemType Directory -Force $Out | Out-Null
if ($Files.Count) {
    if (-not $Lib) { throw '-Files needs -Lib, the package directory that holds them' }
    $cellsCheck = @(@($env:SPIRAL_CELLS_ROOT, (Join-Path $PSScriptRoot '../../../../rig/apps/cells'), (Join-Path $PSScriptRoot '../../cells')) | Where-Object { $_ } | ForEach-Object { $root = $_; @('', 'spi/') | ForEach-Object { Join-Path $root "${_}lib_check.ps1" } } | Where-Object { Test-Path $_ } | Select-Object -First 1)
    if (-not $cellsCheck) { throw 'test-blocks: the Cells lib_check.ps1 was not found (set SPIRAL_CELLS_ROOT, or keep rig/apps/cells beside spiral), so no block could run' }
    foreach ($file in $Files) {
        $fileWatch = [Diagnostics.Stopwatch]::StartNew()
        $raw = Join-Path $Out "$($file.Replace("'", '')).check.txt"
        & (@(@($env:SPIRAL_CELLS_ROOT, (Join-Path $PSScriptRoot '../../../../rig/apps/cells'), (Join-Path $PSScriptRoot '../../cells')) | Where-Object { $_ } | ForEach-Object { $root = $_; @('', 'spi/') | ForEach-Object { Join-Path $root "${_}lib_check.ps1" } } | Where-Object { Test-Path $_ } | Select-Object -First 1 -OutVariable cellsRunner)[0]) -Lib $Lib -File $file -RawOut $raw -Show 0 -Compiler $Compiler 2>&1 | Out-Null
        $Reports += "$raw.tests.tsv"
        [Console]::Out.WriteLine("test-blocks: $file $([int]$fileWatch.Elapsed.TotalSeconds) s")
    }
}
if (-not $Reports.Count) { throw 'nothing to convert: pass -Lib with -Files, or -Reports <*.tests.tsv>' }
$backendOf = @{ c = 'C'; zig = 'Zig'; rust = 'Rust'; fsharp = 'Fsharp'; gleam = 'Gleam'; typescript = 'TypeScript'; python = 'Python'; lua = 'Lua'; lean = 'Lean'; delphi = 'Pascal'; pascal = 'Pascal'; cuda = 'Cuda'; kotlin = 'Kotlin'; swift = 'Swift'; wasm = 'Wasm'; bend = 'Bend'; wgsl = 'Wgsl' }
$columns = 'id', 'backend', 'suite', 'compile', 'compile_ms', 'residual', 'native', 'native_ms', 'exit', 'stdout', 'oracle', 'baseline', 'detail', 'run_ms'
$rows = foreach ($report in $Reports) {
    if (-not (Test-Path $report)) { Write-Host "missing report, its file yields no rows: $report"; continue }
    foreach ($test in @(@(Get-Content -LiteralPath $report) | Select-Object -Skip $(if ((Get-Content -LiteralPath $report -TotalCount 1) -eq 'test_row v1') { 1 } else { 0 }) | ConvertFrom-Csv -Delimiter "`t")) {
        $ran = $test.Status -in 'passed', 'failed'
        [pscustomobject][ordered]@{
            id = "testblocks/$($test.File)/$($test.Test)"
            backend = if ($backendOf.ContainsKey($test.Target)) { $backendOf[$test.Target] } else { $test.Target }
            suite = 'testblocks'
            compile = if ($ran) { 'ok' } else { 'error' }
            compile_ms = $test.Ms
            residual = ''
            native = if ($ran) { 'ran' } else { $test.Status }
            native_ms = $test.Ms
            exit = switch ($test.Status) { 'passed' { '0' } 'failed' { '1' } default { '' } }
            stdout = ''
            oracle = if ($test.Status -eq 'passed') { 'agree' } elseif ($test.Status -eq 'failed') { 'DISAGREE' } else { "not-run-$($test.Status)" }
            baseline = ''
            detail = "vs its inline expectation: cells $($test.Status)$(if ($test.Memo) { " memo=$($test.Memo)" })"
            run_ms = '0'
        }
    }
}
$lines = @($columns -join "`t") + @($rows | ForEach-Object { $row = $_; ($columns | ForEach-Object { $row.$_ }) -join "`t" })
[IO.File]::WriteAllText((Join-Path $Out 'results.tsv'), ($lines -join "`n") + "`n", [Text.UTF8Encoding]::new($false))
$disagree = @($rows | Where-Object oracle -eq 'DISAGREE').Count
"test-block rows $(@($rows).Count): agree $(@($rows | Where-Object oracle -eq 'agree').Count), DISAGREE $disagree, not run $(@($rows | Where-Object { $_.oracle -like 'not-run-*' }).Count); run dir $Out"
if ($disagree) { exit 1 }
