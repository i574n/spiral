param([string] $Out = '')
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
Set-StrictMode -Off
if (-not $Out) { $Out = Join-Path ([IO.Path]::GetTempPath()) "package-parity-$PID" }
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

$skip = '/node_modules/|/\.git/|/bin/|/obj/|/target/'
$manifests = @(Get-ChildItem $repo -Recurse -File -Include 'spiral.toml', 'package.spiproj' -ErrorAction Ignore |
        Where-Object { ($_.FullName -replace '\\', '/') -notmatch $skip } |
        Where-Object { -not ($_.Name -eq 'package.spiproj' -and (Test-Path (Join-Path $_.DirectoryName 'spiral.toml'))) } |
        Sort-Object FullName)
$rows = @($manifests | ForEach-Object { "$([IO.Path]::GetRelativePath($repo, $_.FullName) -replace '\\', '/')`t$($_.FullName -replace '\\', '/')" })
[IO.File]::WriteAllLines("$Out/manifests.txt", $rows)
[IO.File]::WriteAllText("$Out/roots.txt", (@($manifests | ForEach-Object { $_.DirectoryName -replace '\\', '/' }) -join ';'))
$hash = { param($path) (Get-FileHash -LiteralPath $path).Hash.Substring(0, 16) }
$oracles = "$($PSScriptRoot.Replace('\', '/'))/self-hosted-oracles"
$pin = [ordered]@{ 'F# compiler' = (Get-Content (Join-Path $bin 'build-identity.json') -Raw | ConvertFrom-Json).sourceSha16 }
foreach ($m in 'manifest', 'resolve', 'shadow', 'order') { $pin["$m.spi"] = & $hash "$work/$m.spi" }
foreach ($k in $pin.Keys) { if (-not $pin[$k]) { throw "package-parity: no $k, so no verdict" } }
"PREFLIGHT $(($pin.Keys | ForEach-Object { "$_ $($pin[$_])" }) -join ' | ') | $($manifests.Count) packages, each one also a root"

$refs = @(Get-ChildItem $bin -Filter '*.dll' | Where-Object { $_.Name -match '^(FSharp\.Control\.AsyncSeq|FParsec|Hopac|Supervisor)' } | ForEach-Object { "#r `"$($_.FullName.Replace('\', '/'))`"" })
[IO.File]::WriteAllText("$Out/roots.fsx", "System.Environment.SetEnvironmentVariable(`"ORACLE_ROOTS`", System.IO.File.ReadAllText `"$Out/roots.txt`")`n")
$env:ORACLE_ROOT = $repo; $env:ORACLE_EXTRA = ''; $env:ORACLE_ROOTS = ''
$fsharp = @{}
foreach ($stage in 'resolve', 'shadow', 'order') {
    $script = "$Out/$stage.fsx"
    [IO.File]::WriteAllLines($script, [string[]]($refs + "#r `"$($bin.Replace('\', '/'))/SpiralCompilerCore.dll`"" + "#load `"$Out/roots.fsx`"" + "#load `"$oracles/package-$stage-dump.fsx`""))
    $env:ORACLE_OUT = "$Out/fsharp-$stage.tsv"
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $log = & $dotnet fsi --quiet $script 2>&1
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $env:ORACLE_OUT)) { $log | Select-Object -Last 6; throw "package-parity: the F# $stage dump failed" }
    $fsharp[$stage] = [math]::Round($watch.Elapsed.TotalSeconds, 1)
}
$resolved = [IO.File]::ReadAllLines("$Out/fsharp-resolve.tsv") | Where-Object { ($_ -split "`t")[1] -match '^(status|moduleDir|packageDir|package\.\d+|link\.\d+)$' }
[IO.File]::WriteAllLines("$Out/fsharp-resolve.tsv", [string[]] @($resolved))

$driver = @'
:< sm'_operators

:= main () : i32 =
    ?= env::command_line_arguments () ?|
    | stage :: root :: roots :: manifests :: out :: _ =>
        := text = file_system::read_all_text roots
        := n =
            ? stage = "resolve"
            ?> resolve::dump_resolved root manifests out
            |? stage = "shadow"
            ?> shadow::dump_shadow root text out
            |: order::dump_order root text out
        console::write_line ("rows " ++# sm'::format n)
        0i32
    | _ => 2i32
'@
$project = [IO.File]::ReadAllText("$work/package.spiproj").Replace("`r`n", "`n") -replace '(?m)^packageDir:.*$', "packageDir: $repo/lib"
[IO.File]::WriteAllText("$work/package.spiproj", $project.TrimEnd() + "`n    package_driver`n")
[IO.File]::WriteAllText("$work/package_driver.spi", $driver.Replace("`r`n", "`n"))
function Build-Driver([string] $tag) {
    Push-Location $work
    try { $log = & $dotnet $dll --backend Rust package_driver.spi "$Out/$tag.rs" 2>&1 } finally { Pop-Location }
    if (-not (Test-Path "$Out/$tag.rs")) { throw "package-parity: the $tag program did not compile$([Environment]::NewLine)$(($log | Where-Object { "$_" -notmatch 'WTY-' } | Select-Object -Last 6) -join [Environment]::NewLine)" }
    $exe = "$Out/$tag$(if ($IsWindows) { '.exe' })"
    $log = & $tools.Rustc -C opt-level=3 -C lto=thin -C codegen-units=1 --edition 2021 -A warnings -o $exe "$Out/$tag.rs" 2>&1
    if (-not (Test-Path $exe)) { throw "package-parity: rustc failed for $tag$([Environment]::NewLine)$(($log | Where-Object { "$_" -match '^error' } | Select-Object -First 4) -join [Environment]::NewLine)" }
    $exe
}
function Read-Keyed([string] $path) {
    $table = [Collections.Generic.Dictionary[string, string]]::new([StringComparer]::Ordinal)
    foreach ($line in [IO.File]::ReadAllLines($path)) { $p = $line -split "`t", 3; if ($p.Count -eq 3) { $table["$($p[0])`t$($p[1])"] = $p[2] } }
    $table
}
function Get-Different([string] $exe, [string] $stage) {
    $mine = "$Out/spiral-$stage.tsv"
    Remove-Item $mine -ErrorAction Ignore
    $watch = [Diagnostics.Stopwatch]::StartNew()
    & $exe $stage $repo "$Out/roots.txt" "$Out/manifests.txt" $mine | Out-Null
    $script:seconds = [math]::Round($watch.Elapsed.TotalSeconds, 1)
    if (-not (Test-Path $mine)) { throw "package-parity: the Spiral $stage step wrote nothing" }
    $want = Read-Keyed "$Out/fsharp-$stage.tsv"
    $have = Read-Keyed $mine
    $script:same = 0
    $script:stopped = 0
    foreach ($key in $have.Keys) {
        $root = ($key -split "`t", 2)[0]
        if ($stage -eq 'shadow' -and $want.ContainsKey("$root`tstatus") -and $want["$root`tstatus"] -eq 'infer-error') { $script:stopped++; continue }
        if (-not $want.ContainsKey($key)) { "only Spiral`t$key" }
        elseif ($want[$key] -cne $have[$key]) { "differ`t$key" }
        else { $script:same++ }
    }
    foreach ($key in $want.Keys) {
        if (-not $have.ContainsKey($key) -and ($stage -ne 'shadow' -or $want[$key] -match '^(include |package )')) { "only F#`t$key" }
    }
}
function Get-Rejected([string[]] $different) {
    foreach ($group in $different | Where-Object { $_ -like 'only Spiral*' } | ForEach-Object { $p = $_ -split "`t"; [pscustomobject]@{ Root = $p[1]; Name = $p[2] -replace '^(term|ty)\.', ''; Key = $_ } } | Group-Object Root) {
        $dir = Join-Path $repo $group.Name
        $file = Get-ChildItem -LiteralPath $dir -Filter *.spi -File | Select-Object -First 1
        if (-not $file) { continue }
        Push-Location -LiteralPath $dir
        try { $errors = @(& $dotnet $dll --check $file.Name 2>&1 | ForEach-Object { "$_" }) } finally { Pop-Location }
        foreach ($row in $group.Group) { if ($errors -match "In the definition: $([regex]::Escape($row.Name))\.") { $row.Key } }
    }
}
$real = Build-Driver 'spiral'
$open = 0
foreach ($stage in 'resolve', 'shadow', 'order') {
    $different = @(Get-Different $real $stage)
    $known = if ($stage -eq 'shadow' -and $different) { @(Get-Rejected $different) } else { @() }
    $left = @($different | Where-Object { $_ -notin $known })
    $open += $left.Count
    "$($stage.ToUpper()) $same rows the same, $($left.Count) different; $stopped left out where F# stops at a type error, $($known.Count) names F# rejects; F# $($fsharp[$stage]) s with start-up, Spiral $seconds s"
    $left | Select-Object -First 10 | ForEach-Object { "    $($_ -replace "`t", ' ')" }
}

$mistakes = @{
    'resolve.spi' = '| None => canonical_directory (combine pdir "..")', '| None => canonical_directory pdir'
    'shadow.spi'  = '| None => include_into env r::dir acc (own_keys r::dir)', '| None => acc'
    'order.spi'   = '((d, link_set deps) :: g)', '((d, deps) :: g)'
}
foreach ($file in $mistakes.Keys) {
    $text = [IO.File]::ReadAllText("$work/$file")
    $right, $wrong = $mistakes[$file]
    if ([regex]::Matches($text, [regex]::Escape($right)).Count -ne 1) { throw "package-parity: the planted mistake has no place to go in $file" }
    [IO.File]::WriteAllText("$work/$file", $text.Replace($right, $wrong))
}
$mutant = Build-Driver 'mutant'
$caught = 0
foreach ($stage in 'resolve', 'shadow', 'order') {
    $n = @(Get-Different $mutant $stage).Count
    "MUTANT $stage differs on $n rows, which must be above 0"
    if ($n) { $caught++ }
}
$green = $open -eq 0 -and $caught -eq 3
"VERDICT $(if ($green) { 'GREEN' } else { 'RED' })"
exit $(if ($green) { 0 } else { 1 })
