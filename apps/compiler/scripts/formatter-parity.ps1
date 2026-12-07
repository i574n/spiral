param([string[]] $Stages = @('layout-nodes', 'marks', 'fit', 'literals', 'literals-macro', 'aswritten', 'block', 'format'), [string] $Root = '', [string] $Out = '')
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
Set-StrictMode -Off
if (-not $Out) { $Out = Join-Path ([IO.Path]::GetTempPath()) "formatter-parity-$PID" }
$Out = $Out -replace '\\', '/'
New-Item -ItemType Directory -Force $Out | Out-Null
$dotnet = Resolve-SpiralDotnet
$dll = Get-SpiralCompilerDll 'single-flight'
$bin = Split-Path $dll
$tools = Get-SpiralNativeTools
$repo = (Resolve-Path (Join-Path $BundleRoot '../..')).Path -replace '\\', '/'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
$env:SPIRAL_LIB_ROOT = "$repo/lib"
$work = "$Out/spi"
if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
Copy-Item -LiteralPath (Join-Path $BundleRoot 'spi') $work -Recurse

$table = [ordered]@{
    'layout-nodes'   = @{ Module = 'layout_nodes'; Dump = 'dump_layout_nodes'; Right = ':~ simplify (nodes : list node) : list node = simplified nodes []'; Wrong = ':~ simplify (nodes : list node) : list node = nodes' }
    'marks'          = @{ Module = 'marks'; Dump = 'dump_marks'; Right = '| AuthoredBreak => "⟦B⟧"'; Wrong = '| AuthoredBreak => "⟦C⟧"' }
    'fit'            = @{ Module = 'fit'; Dump = 'dump_fit'; Right = 'layout_nodes::comma_before_keyword nodes'; Wrong = 'not (layout_nodes::comma_before_keyword nodes)' }
    'literals'       = @{ Module = 'literals'; Dump = 'dump_literals'; Right = '|: "^^ ")'; Wrong = '|: "^ ")' }
    'literals-macro' = @{ Module = 'literals_macro'; Dump = 'dump_macro_lines'; Right = 'n >= 24 && n > best_length'; Wrong = 'n >= 100000 && n > best_length' }
    'aswritten'      = @{ Module = 'aswritten'; Dump = 'dump_aswritten'; Right = 'relaid = [ (first, last) ]'; Wrong = 'relaid = [ (first, first) ]' }
    'block'          = @{ Module = 'layout_block'; Dump = 'dump_block'; Right = '"=> " ++# complete_text c body'; Wrong = '"=>  " ++# complete_text c body' }
    'format'         = @{ Module = 'reflow'; Dump = 'dump_format'; Right = 'marked_row (pad l::indent l::text)'; Wrong = 'marked_row (pad (l::indent + 4i32) l::text)' }
}
foreach ($s in $Stages) { if (-not $table[$s]) { throw "formatter-parity: no stage named $s; there are $($table.Keys -join ', ')" } }
$modules = [Text.StringBuilder]::new()
foreach ($f in Get-ChildItem $work -Filter '*.spi' | Sort-Object Name) { [void] $modules.Append((Get-FileHash -LiteralPath $f.FullName).Hash) }
$digest = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::ASCII.GetBytes($modules.ToString()))).Substring(0, 16)
"PREFLIGHT F# compiler $((Get-Content (Join-Path $bin 'build-identity.json') -Raw | ConvertFrom-Json).sourceSha16) | Spiral modules $digest | stages $($Stages -join ' ') | corpus $(if ($Root) { $Root } else { 'the whole repository' })"

$refs = @(Get-ChildItem $bin -Filter '*.dll' | Where-Object { $_.Name -match '^(FSharp\.Control\.AsyncSeq|FParsec|Hopac|Supervisor)' } | ForEach-Object { "#r `"$($_.FullName.Replace('\', '/'))`"" })
$oracles = "$($PSScriptRoot.Replace('\', '/'))/self-hosted-oracles"
$corpus = if ($Root) { "$repo/$Root" } else { $repo }
$env:ORACLE_ROOT = $corpus
$driver = @"
:< sm'_operators

:= main () : i32 =
    ?= env::command_line_arguments () ?|
    | stage :: root :: list :: out :: _ =>
        := n =
$($i = 0; ($Stages | ForEach-Object { $lead = if ($i++) { '            |? ' } else { '            ? ' }; "${lead}stage = `"$_`"`n            ?> $($table[$_].Module)::$($table[$_].Dump) root list out" }) -join "`n")
            |: 0i32
        console::write_line ("rows " ++# sm'::format n)
        0i32
    | _ => 2i32
"@
$project = [IO.File]::ReadAllText("$work/package.spiproj").Replace("`r`n", "`n") -replace '(?m)^packageDir:.*$', "packageDir: $repo/lib"
[IO.File]::WriteAllText("$work/package.spiproj", $project.TrimEnd() + "`n    formatter_driver`n")
[IO.File]::WriteAllText("$work/formatter_driver.spi", $driver.Replace("`r`n", "`n") + "`n")
function Build-Driver([string] $tag) {
    Push-Location $work
    try { $log = & $dotnet $dll --backend Rust formatter_driver.spi "$Out/$tag.rs" 2>&1 } finally { Pop-Location }
    if (-not (Test-Path "$Out/$tag.rs")) { throw "formatter-parity: the $tag program did not compile$([Environment]::NewLine)$(($log | Where-Object { "$_" -notmatch 'WTY-' } | Select-Object -Last 6) -join [Environment]::NewLine)" }
    $exe = "$Out/$tag$(if ($IsWindows) { '.exe' })"
    $log = & $tools.Rustc -C opt-level=3 -C lto=thin -C codegen-units=1 --edition 2021 -A warnings -o $exe "$Out/$tag.rs" 2>&1
    if (-not (Test-Path $exe)) { throw "formatter-parity: rustc failed for $tag$([Environment]::NewLine)$(($log | Where-Object { "$_" -match '^error' } | Select-Object -First 4) -join [Environment]::NewLine)" }
    $exe
}
function Read-Counted([string] $path) {
    $counts = [Collections.Generic.Dictionary[string, int]]::new([StringComparer]::Ordinal)
    foreach ($line in [IO.File]::ReadLines($path)) { $n = 0; [void] $counts.TryGetValue($line, [ref] $n); $counts[$line] = $n + 1 }
    $counts
}
function Measure-Difference([string] $exe, [string] $stage) {
    $mine = "$Out/spiral-$stage.tsv"
    Remove-Item $mine -ErrorAction Ignore
    $watch = [Diagnostics.Stopwatch]::StartNew()
    if ($IsWindows) { & $exe $stage $corpus "$Out/list-$stage.txt" $mine | Out-Null } else { & bash -c "ulimit -s unlimited; '$exe' $stage '$corpus' '$Out/list-$stage.txt' '$mine'" | Out-Null }
    $script:seconds = [math]::Round($watch.Elapsed.TotalSeconds, 1)
    if (-not (Test-Path $mine)) { throw "formatter-parity: the Spiral $stage stage wrote nothing" }
    $want = Read-Counted "$Out/fsharp-$stage.tsv"
    $have = Read-Counted $mine
    $differ = 0
    $script:total = 0
    $script:example = $null
    foreach ($row in $want.Keys) {
        $n = 0; [void] $have.TryGetValue($row, [ref] $n)
        $script:total += $want[$row]
        if ($n -lt $want[$row]) { $differ += $want[$row] - $n; if (-not $script:example) { $script:example = $row } }
    }
    foreach ($row in $have.Keys) { $n = 0; [void] $want.TryGetValue($row, [ref] $n); if ($have[$row] -gt $n) { $differ += $have[$row] - $n } }
    $differ
}
$fsharp = @{}
foreach ($stage in $Stages) {
    $script = "$Out/$stage.fsx"
    [IO.File]::WriteAllLines($script, [string[]]($refs + "#r `"$($bin.Replace('\', '/'))/SpiralCompilerCore.dll`"" + "#load `"$oracles/$stage-dump.fsx`""))
    $env:ORACLE_OUT = "$Out/fsharp-$stage.tsv"; $env:ORACLE_LIST_OUT = "$Out/list-$stage.txt"
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $log = & $dotnet fsi --quiet $script 2>&1
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $env:ORACLE_OUT)) { $log | Select-Object -Last 6; throw "formatter-parity: the F# $stage dump failed" }
    $fsharp[$stage] = [math]::Round($watch.Elapsed.TotalSeconds, 1)
}
$real = Build-Driver 'spiral'
$bad = 0; $slow = 0
foreach ($stage in $Stages) {
    $differ = Measure-Difference $real $stage
    $bad += $differ
    if ($seconds -gt $fsharp[$stage]) { $slow++ }
    "$($stage.ToUpper()) $total rows, $differ different; F# $($fsharp[$stage]) s with start-up, Spiral $seconds s$(if ($seconds -gt $fsharp[$stage]) { ' SLOWER' })"
    if ($differ) { "    e.g. $($script:example.Substring(0, [Math]::Min(240, $script:example.Length)).Replace("`t", ' '))" }
}
$caught = 0
foreach ($stage in $Stages) {
    $row = $table[$stage]
    $file = "$work/$($row.Module).spi"
    $text = [IO.File]::ReadAllText($file)
    if ([regex]::Matches($text, [regex]::Escape($row.Right)).Count -ne 1) { throw "formatter-parity: the planted mistake has no place to go in $($row.Module)" }
    [IO.File]::WriteAllText($file, $text.Replace($row.Right, $row.Wrong))
    try { $n = Measure-Difference (Build-Driver "mutant-$stage") $stage } finally { [IO.File]::WriteAllText($file, $text) }
    "MUTANT $stage differs on $n rows, which must be above 0"
    if ($n -gt 0) { $caught++ }
}
$green = $bad -eq 0 -and $slow -eq 0 -and $caught -eq $Stages.Count
"VERDICT $(if ($green) { 'GREEN' } else { 'RED' }) ($bad different rows, $slow stages slower than F#, $caught of $($Stages.Count) mistakes caught)"
exit $(if ($green) { 0 } else { 1 })
