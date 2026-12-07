param([int] $Every = 6, [string] $Out = '')
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
. (Join-Path $PSScriptRoot 'corpus.ps1')
Set-StrictMode -Off
if (-not $Out) { $Out = Join-Path ([IO.Path]::GetTempPath()) "prepass-parity-$PID" }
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

$samples = @(Get-ChildItem (Join-Path $BundleRoot 'samples') -Directory |
        Where-Object { (Test-Path (Join-Path $_.FullName 'package.spiproj')) -and (Test-Path (Join-Path $_.FullName 'main.spi')) } |
        Sort-Object Name)
$families = @(New-FamilyPrograms $BundleRoot "$Out/families")
$pick = @(0..($samples.Count - 1) | Where-Object { $_ % $Every -eq 0 } | ForEach-Object { $samples[$_] }) + @($families | ForEach-Object { Get-Item $_.Directory })
$oracle = "$($PSScriptRoot.Replace('\', '/'))/self-hosted-oracles/prepass-dump.fsx"
$hash = { param($path) (Get-FileHash -LiteralPath $path).Hash.Substring(0, 16) }
$all = [Text.StringBuilder]::new()
foreach ($d in $pick) { [void] $all.Append((Get-FileHash -LiteralPath (Join-Path $d.FullName 'main.spi')).Hash) }
$corpus = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::ASCII.GetBytes($all.ToString()))).Substring(0, 16)
$pin = [ordered]@{
    'F# compiler' = (Get-Content (Join-Path $bin 'build-identity.json') -Raw | ConvertFrom-Json).sourceSha16
    'dump printer' = & $hash $oracle
    'reader prepass_read.spi' = & $hash "$work/prepass_read.spi"
    'typed model prepass.spi' = & $hash "$work/prepass.spi"
    "corpus of $($pick.Count) programs, $(($families.Cases | Measure-Object -Sum).Sum) test cases among them" = $corpus
}
foreach ($k in $pin.Keys) { if (-not $pin[$k]) { throw "prepass-parity: no $k, so no verdict" } }
"PREFLIGHT $(($pin.Keys | ForEach-Object { "$_ $($pin[$_])" }) -join ' | ')"

$refs = @(Get-ChildItem $bin -Filter '*.dll' | Where-Object { $_.Name -match '^(FSharp\.Control\.AsyncSeq|FParsec|Hopac|Supervisor)' } | ForEach-Object { "#r `"$($_.FullName.Replace('\', '/'))`"" })
[IO.File]::WriteAllLines("$Out/oracle.fsx", [string[]]($refs + "#r `"$($bin.Replace('\', '/'))/SpiralCompilerCore.dll`"" + "#load `"$oracle`""))
$env:ORACLE_ROOT = $repo; $env:ORACLE_OUT = "$Out/fsharp.tsv"; $env:ORACLE_ROOTS = $pick.FullName -join ';'
$watch = [Diagnostics.Stopwatch]::StartNew()
$log = & $dotnet fsi --quiet "$Out/oracle.fsx" 2>&1
if ($LASTEXITCODE -ne 0) { $log | Select-Object -Last 5; throw 'prepass-parity: the F# dump failed' }
$fsharpSeconds = $watch.Elapsed.TotalSeconds
$rows = @([IO.File]::ReadAllLines("$Out/fsharp.tsv") | ForEach-Object { $c = $_ -split "`t", 3; if ($c.Count -eq 3 -and $c[1] -like 'term.*') { $c[2] } })
[IO.File]::WriteAllText("$Out/rows.txt", ($rows -join "`n"))
$megabytes = (Get-Item "$Out/rows.txt").Length / 1MB
"DUMP $($rows.Count) rows, $([math]::Round($megabytes, 1)) MB, written by F# in $([int]$fsharpSeconds) s (start-up and inference included)"

$driver = @'
:< sm'_operators

:= main () : i32 =
    ?= env::command_line_arguments () ?|
    | input :: output :: _ =>
        := rows = sm'::split_list "\n" (file_system::read_all_text input)
        := same, seen, typed =
            listm::fold
                \ ((same, seen, typed) : i32 * i32 * i32) (row : string) =>
                    := t = prepass_read::read row
                    (? prepass_read::print t = row ?> same + 1 |: same), prepass_read::nodes t seen, (?= fst (prepass::expr_of (prepass::fresh t) t) ?| | Some _ => typed + 1 | None => typed)
                (0, 0, 0)
                rows
        file_system::write_all_text output (sm'::format same ++# " " ++# sm'::format seen ++# " " ++# sm'::format typed)
        0i32
    | _ => 2i32
'@
$project = [IO.File]::ReadAllText("$work/package.spiproj").Replace("`r`n", "`n") -replace '(?m)^packageDir:.*$', "packageDir: $repo/lib"
[IO.File]::WriteAllText("$work/package.spiproj", $project.TrimEnd() + "`n    prepass_driver`n")
[IO.File]::WriteAllText("$work/prepass_driver.spi", $driver.Replace("`r`n", "`n"))
function Build-Reader([string] $tag) {
    Push-Location $work
    try { $log = & $dotnet $dll --backend Rust prepass_driver.spi "$Out/$tag.rs" 2>&1 } finally { Pop-Location }
    if (-not (Test-Path "$Out/$tag.rs")) { throw "prepass-parity: the $tag program did not compile$([Environment]::NewLine)$(($log | Where-Object { "$_" -notmatch 'WTY-' } | Select-Object -Last 6) -join [Environment]::NewLine)" }
    $exe = "$Out/$tag$(if ($IsWindows) { '.exe' })"
    $log = & $tools.Rustc -C opt-level=3 -C lto=thin -C codegen-units=1 --edition 2021 -A warnings -o $exe "$Out/$tag.rs" 2>&1
    if (-not (Test-Path $exe)) { throw "prepass-parity: rustc failed for $tag$([Environment]::NewLine)$(($log | Where-Object { "$_" -match '^error' } | Select-Object -First 4) -join [Environment]::NewLine)" }
    $exe
}
function Read-Back([string] $exe) {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    if ($IsWindows) { & $exe "$Out/rows.txt" "$Out/read.txt" | Out-Null } else { & bash -c "ulimit -s unlimited; '$exe' '$Out/rows.txt' '$Out/read.txt'" | Out-Null }
    $seconds = $watch.Elapsed.TotalSeconds
    $same, $seen, $typed = [IO.File]::ReadAllText("$Out/read.txt").Trim() -split ' '
    [pscustomobject]@{ Same = [int]$same; Nodes = [int]$seen; Typed = [int]$typed; Seconds = $seconds }
}
$reader = [IO.File]::ReadAllText("$work/prepass_read.spi")
$mine = Read-Back (Build-Reader 'reader')
"PARITY $($mine.Same) of $($rows.Count) rows read and printed back byte for byte, $($mine.Nodes) nodes"
"TYPED $($mine.Typed) of $($rows.Count) rows decode into the typed expressions"
"THROUGHPUT Spiral reads, prints and types the dump at $([math]::Round($megabytes / $mine.Seconds, 1)) MB per second"

$right = 'emit b (" -> " :: emit a acc)'
if ([regex]::Matches($reader, [regex]::Escape($right)).Count -ne 1) { throw 'prepass-parity: the planted mistake has no place to go' }
[IO.File]::WriteAllText("$work/prepass_read.spi", $reader.Replace($right, 'emit b (" => " :: emit a acc)'))
$mutant = Read-Back (Build-Reader 'mutant')
"MUTANT (a pair's arrow changed) breaks $($rows.Count - $mutant.Same) rows, which must be above 0"
[IO.File]::WriteAllText("$work/prepass_read.spi", $reader)
$types = [IO.File]::ReadAllText("$work/prepass.spi")
$right = '| "ELet" =>'
if ([regex]::Matches($types, [regex]::Escape($right)).Count -ne 1) { throw 'prepass-parity: the planted type mistake has no place to go' }
[IO.File]::WriteAllText("$work/prepass.spi", $types.Replace($right, '| "ELetMistake" =>'))
$untyped = Read-Back (Build-Reader 'untyped')
"MUTANT (one constructor unknown) leaves $($rows.Count - $untyped.Typed) rows untyped, which must be above 0"
$green = $rows.Count -gt 0 -and $mine.Typed -eq $rows.Count -and $untyped.Typed -lt $rows.Count -and $mine.Same -eq $rows.Count -and $mutant.Same -lt $rows.Count
"VERDICT $(if ($green) { 'GREEN' } else { 'RED' })"
exit $(if ($green) { 0 } else { 1 })
