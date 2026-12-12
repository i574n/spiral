param(
    [Parameter(Mandatory)][string]$Repro,
    [string]$Backend = 'Rust',
    [string]$Oracle = 'C',
    [string]$Out = '',
    [int]$MaxTests = 600,
    [switch]$Promote
)
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
$dotnet = Resolve-SpiralDotnet
$dll = Get-SpiralCompilerDll 'single-flight'
$tools = Get-SpiralNativeTools
$libDir = (Resolve-Path (Join-Path $BundleRoot '../../lib')).Path -replace '\\', '/'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
$exeSuffix = if ($IsWindows) { '.exe' } else { '' }
$ext = @{ C = 'c'; Rust = 'rs'; Zig = 'zig'; Lua = 'lua' }
foreach ($b in $Backend, $Oracle) { if (-not $ext.ContainsKey($b)) { throw "fuzz-reduce: backend $b has no native runner here (C, Rust, Zig, Lua)" } }
if (-not $Out) { $Out = Join-Path $Repro 'reduced' }
$work = Join-Path $Out 'work'
New-Item -ItemType Directory -Force $Out, $work | Out-Null
$manifest = "packageDir = '$libDir'`npackages = ['|core-', 'spiral-']`nmodules = '''`nmain`n'''`n"

function Invoke-Native([string]$Back, [string]$Source, [string]$Dir) {
    $exe = Join-Path $Dir "main_$($Back.ToLower())$exeSuffix"
    Remove-Item $exe -ErrorAction Ignore
    switch ($Back) {
        'C' { & $tools.CC -O1 -w -o $exe $Source -lm *> (Join-Path $Dir 'build.log') }
        'Rust' { & $tools.Rustc -O --edition 2021 -o $exe $Source *> (Join-Path $Dir 'build.log') }
        'Zig' { & $tools.Zig build-exe -O ReleaseFast "-femit-bin=$exe" $Source *> (Join-Path $Dir 'build.log') }
        'Lua' { $exe = $null }
    }
    if ($Back -ne 'Lua' -and -not (Test-Path $exe)) { return 'build-fail' }
    $psi = if ($Back -eq 'Lua') { [Diagnostics.ProcessStartInfo]::new($tools.Lua) } else { [Diagnostics.ProcessStartInfo]::new($exe) }
    if ($Back -eq 'Lua') { $psi.ArgumentList.Add($Source) }
    $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.UseShellExecute = $false
    $p = [Diagnostics.Process]::Start($psi)
    $o = $p.StandardOutput.ReadToEndAsync()
    if (-not $p.WaitForExit(20000)) { $p.Kill($true); return 'run-timeout' }
    "ran out=$($o.Result.Trim()) exit=$($p.ExitCode)"
}

function Get-Outcome([string]$Text, [string]$Back) {
    $dir = Join-Path $work $Back.ToLower()
    New-Item -ItemType Directory -Force $dir | Out-Null
    [IO.File]::WriteAllText((Join-Path $dir 'main.spi'), $Text)
    [IO.File]::WriteAllText((Join-Path $dir 'spiral.toml'), $manifest)
    $target = Join-Path $dir "main.$($ext[$Back])"
    Remove-Item $target -ErrorAction Ignore
    Push-Location $dir
    $log = @(& $dotnet $dll --backend $Back main.spi $target 2>&1 | ForEach-Object { "$_" })
    $rc = $LASTEXITCODE
    Pop-Location
    if ($rc -ne 0 -or -not (Test-Path $target)) {
        $first = @($log | Where-Object { $_ -match 'error|Error|cannot|Cannot|expected|Expected' } | Select-Object -First 1)
        $line = if ($first.Count) { $first[0] } else { "rc $rc" }
        $line = $line -replace '[A-Za-z]:?[\\/][^\s:]*', '<path>' -replace '\d+', 'N' -replace '\s+', ' '
        return "compile-error $($line.Trim().Substring(0, [Math]::Min(160, $line.Trim().Length)))"
    }
    Invoke-Native $Back $target $dir
}

$script:tests = 0
function Get-Signature([string]$Text) {
    $script:tests++
    $a = Get-Outcome $Text $Backend
    if (-not $a.StartsWith('ran ')) { return "$Backend $a" }
    $o = Get-Outcome $Text $Oracle
    if (-not $o.StartsWith('ran ')) { return 'invalid oracle' }
    if ($a -eq $o) { return 'agree' }
    "$Backend disagrees with $Oracle"
}

function Split-Blocks([string]$Text) {
    $blocks = [Collections.Generic.List[string]]::new()
    $cur = [Collections.Generic.List[string]]::new()
    foreach ($l in ($Text -replace "`r`n", "`n").TrimEnd("`n") -split "`n") {
        if ($l.Length -gt 0 -and -not [char]::IsWhiteSpace($l[0]) -and -not $l.StartsWith('//') -and $cur.Count) { $blocks.Add(($cur -join "`n")); $cur.Clear() }
        $cur.Add($l)
    }
    if ($cur.Count) { $blocks.Add(($cur -join "`n")) }
    , $blocks.ToArray()
}

function Test-Pinned([string]$Block) { $Block.StartsWith(':<') -or $Block -match '^:= main\b' }

function Invoke-Ddmin([string[]]$Units, [bool[]]$Pinned, [scriptblock]$Join, [string]$Want) {
    $keep = [Collections.Generic.List[int]]::new()
    for ($i = 0; $i -lt $Units.Count; $i++) { if (-not $Pinned[$i]) { $keep.Add($i) } }
    $n = 2
    while ($keep.Count -ge 1 -and $script:tests -lt $MaxTests) {
        $size = [Math]::Ceiling($keep.Count / $n)
        $reduced = $false
        for ($s = 0; $s -lt $keep.Count -and $script:tests -lt $MaxTests; $s += $size) {
            $drop = [Collections.Generic.HashSet[int]]::new([int[]]@($keep | Select-Object -Skip $s -First $size))
            $candidate = @(for ($i = 0; $i -lt $Units.Count; $i++) { if ($Pinned[$i] -or ($keep.Contains($i) -and -not $drop.Contains($i))) { $i } })
            if ((Get-Signature (& $Join $candidate)) -eq $Want) {
                $keep = [Collections.Generic.List[int]]::new([int[]]@($keep | Where-Object { -not $drop.Contains($_) }))
                $n = [Math]::Max($n - 1, 2); $reduced = $true; break
            }
        }
        if (-not $reduced) { if ($size -le 1) { break }; $n = [Math]::Min($n * 2, $keep.Count) }
    }
    , @(for ($i = 0; $i -lt $Units.Count; $i++) { if ($Pinned[$i] -or $keep.Contains($i)) { $i } })
}

$original = [IO.File]::ReadAllText((Join-Path $Repro 'main.spi'))
$want = Get-Signature $original
if ($want.StartsWith("$Backend compile-error") -and "$Backend $(Get-Outcome $original $Oracle)" -eq $want) { $want = 'shared front-end error' }
"fuzz-reduce: $Repro target signature: $want"
if ($want -in 'agree', 'invalid oracle', 'shared front-end error') { "fuzz-reduce: nothing to reduce ($want)"; exit 2 }

$blocks = Split-Blocks $original
$pinned = [bool[]]@($blocks | ForEach-Object { Test-Pinned $_ })
$joinBlocks = { param($idx) (($idx | ForEach-Object { $blocks[$_] }) -join "`n") + "`n" }
$keptBlocks = Invoke-Ddmin $blocks $pinned $joinBlocks $want
$text = & $joinBlocks $keptBlocks
"fuzz-reduce: blocks $($blocks.Count) -> $($keptBlocks.Count) after $script:tests tests"

$lines = ($text.TrimEnd("`n")) -split "`n"
$linePinned = [bool[]]@($lines | ForEach-Object { $_.Length -eq 0 -or -not [char]::IsWhiteSpace($_[0]) })
$joinLines = { param($idx) (($idx | ForEach-Object { $lines[$_] }) -join "`n") + "`n" }
$keptLines = Invoke-Ddmin $lines $linePinned $joinLines $want
$text = & $joinLines $keptLines
"fuzz-reduce: lines $($lines.Count) -> $($keptLines.Count) after $script:tests tests"

$final = Get-Signature $text
if ($final -ne $want) { throw "fuzz-reduce: the reduced program lost the signature ($final)" }
$sha = [Security.Cryptography.SHA256]::Create()
$sigHash = ([BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($want))) -replace '-', '').Substring(0, 12).ToLower()
[IO.File]::WriteAllText((Join-Path $Out 'main.spi'), $text)
[IO.File]::WriteAllText((Join-Path $Out 'signature.txt'), "$want`n$sigHash`n")
$oracleRow = Get-Outcome $text $Oracle
Remove-Item -Recurse -Force $work -ErrorAction Ignore
"fuzz-reduce: DONE signature $sigHash ($want); $script:tests tests; reduced program $(Join-Path $Out 'main.spi')"
if ($Promote) {
    $name = "fuzz_$sigHash"
    $dest = Join-Path $BundleRoot "samples/$name"
    if (Test-Path $dest) { "fuzz-reduce: samples/$name already holds this signature; not promoted again"; exit 0 }
    New-Item -ItemType Directory -Force $dest | Out-Null
    [IO.File]::WriteAllText((Join-Path $dest 'main.spi'), $text)
    [IO.File]::WriteAllText((Join-Path $dest 'spiral.toml'), (ConvertTo-SpiralToml ([pscustomobject]@{ PackageDir = '../../../../lib'; Packages = @('|core-', 'spiral-'); Modules = @('main') })))
    [IO.File]::WriteAllText((Join-Path $dest 'signature.txt'), "$want`n$sigHash`nexpected ($Oracle): $oracleRow`nfrom $Repro`n")
    "fuzz-reduce: promoted to samples/$name; matrix rows to add: 'samples/$name' in the $Backend list (and $Oracle if it is not C); until the cause is fixed the $Backend row is a DISAGREE by design"
}
