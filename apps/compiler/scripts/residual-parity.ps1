param([int] $Every = 6, [string] $Compiler = '', [string] $Out = '')
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
Set-StrictMode -Off
if (-not $Out) { $Out = Join-Path ([IO.Path]::GetTempPath()) "residual-parity-$PID" }
$Out = $Out -replace '\\', '/'
if (Test-Path -LiteralPath $Out) { Remove-Item -LiteralPath $Out -Recurse -Force }
New-Item -ItemType Directory -Force $Out | Out-Null
$dotnet = Resolve-SpiralDotnet
$dll = if ($Compiler) { $Compiler } else { Get-SpiralCompilerDll 'single-flight' }
$tools = Get-SpiralNativeTools
$repo = (Resolve-Path (Join-Path $BundleRoot '../..')).Path -replace '\\', '/'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
$env:SPIRAL_LIB_ROOT = "$repo/lib"
$work = "$Out/spi"
Copy-Item -LiteralPath (Join-Path $BundleRoot 'spi') $work -Recurse
$samples = @(Get-ChildItem (Join-Path $BundleRoot 'samples') -Directory |
        Where-Object { (Test-Path (Join-Path $_.FullName 'package.spiproj')) -and (Test-Path (Join-Path $_.FullName 'main.spi')) } |
        Sort-Object Name)
$pick = @(0..($samples.Count - 1) | Where-Object { $_ % $Every -eq 0 } | ForEach-Object { $samples[$_] })
$all = [Text.StringBuilder]::new()
foreach ($x in $pick) { [void] $all.Append((Get-FileHash -LiteralPath (Join-Path $x.FullName 'main.spi')).Hash) }
$corpus = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::ASCII.GetBytes($all.ToString()))).Substring(0, 16)
$core = (Get-Content (Join-Path (Split-Path $dll) 'build-identity.json') -Raw | ConvertFrom-Json).sourceSha16
$reader = (Get-FileHash "$work/residual_read.spi").Hash.Substring(0, 16)
if (-not $core -or -not $reader) { throw 'residual-parity: the compiler or the reader has no hash, so no verdict' }
"PREFLIGHT F# compiler $core | .NET SDK $(& $dotnet --version) | reader residual_read.spi $reader | corpus of $($pick.Count) samples $corpus"

$dumps = [Collections.Generic.List[string]]::new()
$writerMicroseconds = [long] 0
$watch = [Diagnostics.Stopwatch]::StartNew()
foreach ($x in $pick) {
    $dir = "$Out/dumps/$($x.Name)"
    New-Item -ItemType Directory -Force $dir | Out-Null
    $env:SPIRAL_RESIDUAL_OUT = $dir
    $env:SPIRAL_RESIDUAL_DETAIL = '1'
    Push-Location $x.FullName
    try { $log = @(& $dotnet $dll --backend Rust main.spi "$dir/out.rs" 2>&1) } finally { Pop-Location; $env:SPIRAL_RESIDUAL_OUT = $null; $env:SPIRAL_RESIDUAL_DETAIL = $null }
    $log | ForEach-Object { if ("$_" -match '^residual-dump (\d+) us ') { $writerMicroseconds += [long] $Matches[1] } }
    Get-ChildItem $dir -Filter '*.residual' | ForEach-Object { $dumps.Add(($_.FullName -replace '\\', '/')) }
}
"DUMP $($dumps.Count) residual programs written by F# in $([int]$watch.Elapsed.TotalSeconds) s; the other samples are written not to compile"
if ($dumps.Count -eq 0) { throw 'residual-parity: no sample produced a residual dump' }
[IO.File]::WriteAllLines("$Out/list.txt", $dumps)

$driver = @"
:< sm'_operators

:= main () : i32 =
    ?= env::command_line_arguments () ?|
    | list :: out :: _ =>
        := bad =
            sm'::split_list "\n" (sm'::replace "\r\n" "\n" (file_system::read_all_text list))
            |> listm'::filter \ (path : string) => path <> ""
            |> listm'::filter \ (path : string) =>
                := text = sm'::replace "\r\n" "\n" (file_system::read_all_text path)
                residual_read::round_trip text <> text
        file_system::write_all_text out (sm'::concat_list "\n" bad)
        0i32
    | _ => 2i32
"@
$project = [IO.File]::ReadAllText("$work/package.spiproj").Replace("`r`n", "`n") -replace '(?m)^packageDir:.*$', "packageDir: $repo/lib"
[IO.File]::WriteAllText("$work/package.spiproj", $project.TrimEnd() + "`n    residual_driver`n")
[IO.File]::WriteAllText("$work/residual_driver.spi", $driver.Replace("`r`n", "`n") + "`n")
function Read-Back([string] $tag) {
    Push-Location $work
    try { $log = & $dotnet $dll --backend Rust residual_driver.spi "$Out/$tag.rs" 2>&1 } finally { Pop-Location }
    if (-not (Test-Path "$Out/$tag.rs")) { throw "residual-parity: the $tag program did not compile$([Environment]::NewLine)$(($log | Where-Object { "$_" -notmatch 'WTY-' } | Select-Object -Last 6) -join [Environment]::NewLine)" }
    $exe = "$Out/$tag$(if ($IsWindows) { '.exe' })"
    $log = & $tools.Rustc -C opt-level=3 -C lto=thin -C codegen-units=1 --edition 2021 -A warnings -o $exe "$Out/$tag.rs" 2>&1
    if (-not (Test-Path $exe)) { throw "residual-parity: rustc failed for $tag$([Environment]::NewLine)$(($log | Where-Object { "$_" -match '^error' } | Select-Object -First 4) -join [Environment]::NewLine)" }
    $watch.Restart()
    & $exe "$Out/list.txt" "$Out/$tag.txt" | Out-Null
    $script:seconds = $watch.Elapsed.TotalSeconds
    , @([IO.File]::ReadAllText("$Out/$tag.txt") -split "`n" | Where-Object { $_ })
}
$bad = Read-Back 'reader'
$megabytes = ($dumps | ForEach-Object { (Get-Item $_).Length } | Measure-Object -Sum).Sum / 1MB
"PARITY $($dumps.Count - $bad.Count) of $($dumps.Count) dumps read and printed back byte for byte"
$bad | Select-Object -First 5 | ForEach-Object { "    differs: $_" }
$writer = if ($writerMicroseconds -gt 0) { "F# writes them in $([math]::Round($writerMicroseconds / 1e6, 2)) s (one cold compiler process per sample)" } else { 'F# writer time unknown: this compiler predates the residual-dump time line' }
"THROUGHPUT Spiral reads and prints $([math]::Round($megabytes, 1)) MB in $([math]::Round($seconds, 2)) s; $writer"
$text = [IO.File]::ReadAllText("$work/residual_read.spi")
$right = 'emit_op d "return " o acc'
if ([regex]::Matches($text, [regex]::Escape($right)).Count -ne 1) { throw 'residual-parity: the planted mistake has no place to go' }
[IO.File]::WriteAllText("$work/residual_read.spi", $text.Replace($right, 'emit_op d "return  " o acc'))
$mutant = Read-Back 'mutant'
"MUTANT (one space more after return) breaks $($mutant.Count) dumps, which must be above 0"
$green = $bad.Count -eq 0 -and $mutant.Count -gt 0
"VERDICT $(if ($green) { 'GREEN' } else { 'RED' })"
exit $(if ($green) { 0 } else { 1 })
