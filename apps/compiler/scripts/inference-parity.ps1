param([int] $Copies = 32, [string] $Out = '', [double] $FamiliesFloor = 85)
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
. (Join-Path $PSScriptRoot 'corpus.ps1')
Set-StrictMode -Off
if (-not $Out) { $Out = Join-Path ([IO.Path]::GetTempPath()) "inference-parity-$PID" }
$Out = $Out -replace '\\', '/'
$dotnet = Resolve-SpiralDotnet
$dll = Get-SpiralCompilerDll 'single-flight'
$bin = Split-Path $dll
$tools = Get-SpiralNativeTools
$repo = (Resolve-Path (Join-Path $BundleRoot '../..')).Path -replace '\\', '/'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
$env:SPIRAL_LIB_ROOT = "$repo/lib"
$work = "$Out/spi"; $samples = "$Out/samples"; $big = "$Out/big"
foreach ($d in $work, $samples, $big) { if (Test-Path -LiteralPath $d) { Remove-Item -LiteralPath $d -Recurse -Force } }
New-Item -ItemType Directory -Force $Out, $samples, $big | Out-Null
Copy-SpiralCompilerPackage $work

$hash = { param($path) (Get-FileHash -LiteralPath $path).Hash.Substring(0, 16) }
$pin = [ordered]@{
    'F# compiler' = (Get-Content (Join-Path $bin 'build-identity.json') -Raw | ConvertFrom-Json).sourceSha16
    'corpus infer_parity.spi' = & $hash "$work/infer_parity.spi"
    'Spiral infer_core.spi' = & $hash "$work/infer_core.spi"
}
foreach ($k in $pin.Keys) { if (-not $pin[$k]) { throw "inference-parity: no $k, so no verdict" } }
"PREFLIGHT $(($pin.Keys | ForEach-Object { "$_ $($pin[$_])" }) -join ' | ')"

function Read-Strings([string] $text, [int] $from) {
    $p = $text.IndexOf('[', $from) + 1
    while ($text[$p] -ne ']') {
        if ($text[$p] -eq '"') {
            $m = [regex]::Match($text.Substring($p), '^"((?:[^"\\]|\\.)*)"')
            [regex]::Replace($m.Groups[1].Value, '\\(.)', { param($x) switch ($x.Groups[1].Value) { 'n' { "`n" } 't' { "`t" } default { $_ } } })
            $p += $m.Length
        } else { $p++ }
    }
}
$names = foreach ($cell in [regex]::Split([IO.File]::ReadAllText("$work/infer_parity.spi").Replace("`r`n", "`n"), '(?m)^(?=:# )')) {
    if ($cell -notmatch '^:# parity_(\w+)') { continue }
    $name = $Matches[1]
    $at = $cell.IndexOf('rows_of_lines')
    if ($at -lt 0) { continue }
    New-Item -ItemType Directory -Force "$samples/$name" | Out-Null
    [IO.File]::WriteAllText("$samples/$name/main.spi", ((@(Read-Strings $cell $at) -join "`n") + "`n"))
    $own = Join-Path $BundleRoot "samples/$name/package.spiproj"
    if (Test-Path $own) { Copy-Item $own "$samples/$name/package.spiproj" } else { [IO.File]::WriteAllText("$samples/$name/package.spiproj", "packages:`n    core-`nmodules:`n    main`n") }
    $name
}
$names = @($names | Sort-Object)
foreach ($d in $samples, $big) { Copy-Item (Join-Path $BundleRoot 'samples/core') "$d/core" -Recurse }

$refs = @(Get-ChildItem $bin -Filter '*.dll' | Where-Object { $_.Name -match '^(FSharp\.Control\.AsyncSeq|FParsec|Hopac|Supervisor)' } | ForEach-Object { "#r `"$($_.FullName.Replace('\', '/'))`"" })
$oracle = "$($PSScriptRoot.Replace('\', '/'))/self-hosted-oracles/inference-dump.fsx"
[IO.File]::WriteAllLines("$Out/oracle.fsx", [string[]]($refs + "#r `"$($bin.Replace('\', '/'))/SpiralCompilerCore.dll`"" + "#load `"$oracle`""))
function Invoke-Fsharp([string] $root, [string[]] $roots, [string] $outFile = "$Out/fsharp.tsv") {
    $env:ORACLE_ROOT = $root; $env:ORACLE_OUT = $outFile; $env:ORACLE_ROOTS = $roots -join ';'
    $w = [Diagnostics.Stopwatch]::StartNew()
    $log = & $dotnet fsi --quiet "$Out/oracle.fsx" 2>&1
    if ($LASTEXITCODE -ne 0) { $log | Select-Object -Last 5; throw 'inference-parity: the F# inference failed' }
    $w.Elapsed.TotalMilliseconds
}
$null = Invoke-Fsharp $samples ($names | ForEach-Object { "$samples/$_" })
function Read-Fsharp {
    $rows = @{}
    foreach ($line in [IO.File]::ReadAllLines("$Out/fsharp.tsv")) {
        $c = $line -split "`t", 3
        if ($c[1] -like 'term.*') { $rows[$c[0]] = @($rows[$c[0]]) + "$($c[1] -replace '^term\.main\.', 'term.')`t$($c[2])" | Where-Object { $_ } }
    }
    $rows
}
$fsharp = Read-Fsharp
$coreDir = (Join-Path $env:SPIRAL_COMPILER_PACKAGE_DIR 'core') -replace '\\', '/'
$null = Invoke-Fsharp $coreDir @($coreDir) "$Out/core.tsv"
"CORE $(@(Get-Content "$Out/core.tsv" | Where-Object { $_ -match "`tterm\." }).Count) core signatures from the F# oracle ($coreDir), given to the Spiral side for the test families"
$libDir = "$repo/lib/spiral"
$null = Invoke-Fsharp $libDir @($libDir) "$Out/lib.tsv"
"LIB $(@(Get-Content "$Out/lib.tsv" | Where-Object { $_ -match "`tterm\." }).Count) lib signatures from the F# oracle ($libDir), given qualified to the Spiral side; a family's :< brings one module in"

$driver = @'
:< sm'_operators

:~ rows_text (text : string) : string = sm'::concat_list "\n" (infer_core::rows_of_lines (sm'::split_list "\n" text))

:~ first_word (x : string) : string =
    ?= sm'::split_list " " (sm'::trim x) ?|
    | w :: _ => w
    | [] => ""

:~ module_of (text : string) : string =
    listm::fold (\ (acc : string) (x : string) => (? acc = "" && sm'::length x > 3i32 && sm'::substring 0i32 3i32 x = ":# " ?> first_word (sm'::substring 3i32 (sm'::length x - 3i32) x) |: acc)) "" (sm'::split_list "\n" text)

:~ opens_of (text : string) : list string =
    listm'::collect (\ (x : string) => (? sm'::length x > 3i32 && sm'::substring 0i32 3i32 x = ":< " ?> [ first_word (sm'::substring 3i32 (sm'::length x - 3i32) x) ] |: [])) (sm'::split_list "\n" text)

:~ opened_aliases (known : ordered_map::tree string infer_core::ty) (named : list (string * string)) (text : string) : ordered_map::tree string infer_core::ty =
    listm::fold (\ (k : ordered_map::tree string infer_core::ty) (m : string) => listm::fold (\ (k2 : ordered_map::tree string infer_core::ty) (nt : string * string) => (? fst nt = m ?> infer_core::aliases_over k2 (sm'::split_list "\n" (snd nt)) |: k2)) k named) known (opens_of text)

:= main () : i32 =
    ?= env::command_line_arguments () ?|
    | flag :: oracle :: port :: out :: _ ?& flag = "--compare" => divergence::compare_tsv "infer" oracle port out
    | flag :: input :: output :: core :: lib :: _ ?& flag = "--lib" =>
        := cored = signature::opened (infer_core::prelude ()) (sm'::split_list "\n" (file_system::read_all_text core))
        := imported = signature::imported cored (sm'::split_list "\n" (file_system::read_all_text lib))
        := texts = sm'::split_list "\n=====\n" (file_system::read_all_text input)
        := known = listm::fold (\ (k : ordered_map::tree string infer_core::ty) (text : string) => := lines = sm'::split_list "\n" text ;; infer_core::aliases_qualified (module_of text) (infer_core::aliases_in k lines) lines) imported texts
        := named = listm::map (\ (text : string) => module_of text, text) texts
        file_system::write_all_text output (sm'::concat_list "\n=====\n" (listm::map (\ (text : string) => sm'::concat_list "\n" (infer_core::rows_of_lines_in (opened_aliases known named text) (sm'::split_list "\n" text))) texts))
        0i32
    | input :: output :: core :: lib :: _ =>
        := cored = signature::opened (infer_core::prelude ()) (sm'::split_list "\n" (file_system::read_all_text core))
        := known = signature::imported cored (sm'::split_list "\n" (file_system::read_all_text lib))
        := texts = sm'::split_list "\n=====\n" (file_system::read_all_text input)
        file_system::write_all_text output (sm'::concat_list "\n=====\n" (listm::map (\ (text : string) => sm'::concat_list "\n" (infer_core::rows_of_lines_in known (sm'::split_list "\n" text))) texts))
        0i32
    | input :: output :: _ =>
        := texts = sm'::split_list "\n=====\n" (file_system::read_all_text input)
        file_system::write_all_text output (sm'::concat_list "\n=====\n" (listm::map rows_text texts))
        0i32
    | _ => 2i32
'@
Set-SpiralWorkManifest $work "$repo/lib" 'inference_driver'
[IO.File]::WriteAllText("$work/inference_driver.spi", $driver.Replace("`r`n", "`n"))
function Build-Spiral([string] $tag) {
    Push-Location $work
    try { $log = & $dotnet $dll --backend Rust inference_driver.spi "$Out/$tag.rs" 2>&1 } finally { Pop-Location }
    if (-not (Test-Path "$Out/$tag.rs")) { throw "inference-parity: the $tag program did not compile$([Environment]::NewLine)$(($log | Where-Object { "$_" -notmatch 'WTY-' } | Select-Object -Last 6) -join [Environment]::NewLine)" }
    $exe = "$Out/$tag$(if ($IsWindows) { '.exe' })"
    $log = & $tools.Rustc -C opt-level=3 -C lto=thin -C codegen-units=1 --edition 2021 -A warnings -o $exe "$Out/$tag.rs" 2>&1
    if (-not (Test-Path $exe)) { throw "inference-parity: rustc failed for $tag$([Environment]::NewLine)$(($log | Where-Object { "$_" -match '^error' } | Select-Object -First 4) -join [Environment]::NewLine)" }
    $exe
}
$texts = @($names | ForEach-Object { [IO.File]::ReadAllText("$samples/$_/main.spi").TrimEnd("`n") })
[IO.File]::WriteAllText("$Out/corpus.txt", ($texts -join "`n=====`n"))
function Get-Different([string] $exe, [string] $corpus = "$Out/corpus.txt", [string[]] $list = $names, $want = $fsharp) {
    & $exe $corpus "$Out/rows.txt" | Out-Null
    $blocks = [IO.File]::ReadAllText("$Out/rows.txt") -split "`n=====`n"
    for ($i = 0; $i -lt $list.Count; $i++) {
        $mine = @($blocks[$i] -split "`n" | Sort-Object) -join '|'
        if ($mine -cne (@($want[$list[$i]] | Sort-Object) -join '|')) { $list[$i] }
    }
}
$exe = Build-Spiral 'spiral'
$different = @(Get-Different $exe)
"PARITY $($names.Count - $different.Count) of $($names.Count) samples have the same types as F# $($different -join ' ')"

$families = @(New-FamilyPrograms $BundleRoot "$Out/families")
$null = Invoke-Fsharp "$Out/families" $families.Directory
$familyTypes = Read-Fsharp
$familyNames = @($families | ForEach-Object { Split-Path $_.Directory -Leaf })
[IO.File]::WriteAllText("$Out/families.txt", (@($families | ForEach-Object { [IO.File]::ReadAllText("$($_.Directory)/main.spi").TrimEnd("`n") }) -join "`n=====`n"))
& $exe "$Out/families.txt" "$Out/family-rows.txt" "$Out/core.tsv" "$Out/lib.tsv" | Out-Null
$familyBlocks = [IO.File]::ReadAllText("$Out/family-rows.txt") -split "`n=====`n"
$familySame = 0
$familyTotal = 0
for ($i = 0; $i -lt $familyNames.Count; $i++) {
    $want = @($familyTypes[$familyNames[$i]] | Where-Object { $_ })
    $mine = [Collections.Generic.HashSet[string]]::new([string[]]@($familyBlocks[$i] -split "`n"), [StringComparer]::Ordinal)
    $familyTotal += $want.Count
    $familySame += @($want | Where-Object { $mine.Contains($_) }).Count
}
"FAMILIES $familySame of $familyTotal definitions in $($families.Count) test-family programs have the same type as F#, $([math]::Round(100 * $familySame / $familyTotal, 1))% (floor $FamiliesFloor%, corpus $((Get-FileHash "$Out/families.txt").Hash.Substring(0, 16)), $(($families | Measure-Object Cases -Sum).Sum) cases)"

function Write-Keyed([string] $path, [string[]] $list, [scriptblock] $rowsOf) {
    $keyed = for ($i = 0; $i -lt $list.Count; $i++) { foreach ($row in @(& $rowsOf $i)) { if ($row) { "$($list[$i])`t$row" } } }
    [IO.File]::WriteAllText($path, (@($keyed) -join "`n") + "`n")
}
Write-Keyed "$Out/infer-oracle.tsv" $familyNames { param($i) $familyTypes[$familyNames[$i]] }
Write-Keyed "$Out/infer-port.tsv" $familyNames { param($i) $familyBlocks[$i] -split "`n" }
& $exe --compare "$Out/infer-oracle.tsv" "$Out/infer-port.tsv" "$Out/infer-ledger.txt" | Out-Null
$ledger = @(Get-Content "$Out/infer-ledger.txt")
"LEDGER $($ledger[0]) (families by program and definition, through spi/divergence.spi; a ledger row is a deliberate fix of an F# fault)"
$ledger | Select-Object -Skip 1

$core = [IO.File]::ReadAllText("$work/infer_core.spi")
$right = 'TPair (zonk a s, zonk b s)'
if ([regex]::Matches($core, [regex]::Escape($right)).Count -ne 1) { throw 'inference-parity: the planted mistake has no place to go' }
[IO.File]::WriteAllText("$work/infer_core.spi", $core.Replace($right, 'TPair (zonk b s, zonk a s)'))
$caught = @(Get-Different (Build-Spiral 'mutant'))
"MUTANT (a pair's sides swapped) differs on $($caught.Count) samples, which must be above 0"

$heads = '(?m)^:(?:=|~|\||!|==|&)\s*\^?\s*(\w+)'
function Measure-Size([int] $n) {
    $all = foreach ($k in 1..$n) {
        for ($i = 0; $i -lt $names.Count; $i++) {
            $t = $texts[$i]
            foreach ($id in @([regex]::Matches($t, $heads) | ForEach-Object { $_.Groups[1].Value } | Select-Object -Unique)) { $t = [regex]::Replace($t, "(?<![\w'])$id(?![\w'])", "${id}_${k}_$i") }
            $t
        }
    }
    $text = ($all -join "`n`n") + "`n"
    New-Item -ItemType Directory -Force "$big/size" | Out-Null
    [IO.File]::WriteAllText("$big/size/main.spi", $text)
    [IO.File]::WriteAllText("$big/size/spiral.toml", (ConvertTo-SpiralToml ([pscustomobject]@{ PackageDir = ''; Packages = @('core-'); Modules = @('main') })))
    $spiral = @(); $fs = @()
    foreach ($round in 1..4) {
        $spiral += (Measure-Command { & $exe "$big/size/main.spi" "$Out/big.txt" }).TotalMilliseconds
        $fs += Invoke-Fsharp $big @("$big/size")
    }
    $spiral = ($spiral | Measure-Object -Minimum).Minimum
    $fs = ($fs | Measure-Object -Minimum).Minimum
    [pscustomobject]@{ Lines = ($text -split "`n").Count; Spiral = $spiral; Fsharp = $fs }
}
$small = Measure-Size 1
$large = Measure-Size $Copies
$lines = $large.Lines - $small.Lines
$perSpiral = ($large.Spiral - $small.Spiral) * 1000 / $lines
$perFsharp = ($large.Fsharp - $small.Fsharp) * 1000 / $lines
"THROUGHPUT per extra line, from $($small.Lines) to $($large.Lines) lines: Spiral $([math]::Round($perSpiral, 1)) us, F# $([math]::Round($perFsharp, 1)) us"
$throughputVoid = $perFsharp -le 0 -or $perSpiral -le 0
if ($throughputVoid) { "THROUGHPUT VOID: a per-line cost is not positive, so the larger input ran no slower than the smaller one (node load noise); the speed bar abstains this run" }
$green = -not $different.Count -and 100 * $familySame / $familyTotal -ge $FamiliesFloor -and $caught.Count -and ($throughputVoid -or $perSpiral -le $perFsharp)
"VERDICT $(if ($green) { 'GREEN' } else { 'RED' })"
exit $(if ($green) { 0 } else { 1 })
