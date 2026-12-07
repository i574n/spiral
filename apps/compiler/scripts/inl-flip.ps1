param(
    [Parameter(Mandatory)][string]$Package,
    [Parameter(Mandatory)][string]$File,
    [Parameter(Mandatory)][string]$Name,
    [string[]]$Backend = @('Rust'),
    [string]$Entry = 'main.spi',
    [switch]$Native,
    [string]$Dll,
    [int]$Repeat = 2,
    [string]$Out,
    [switch]$InPlace
)
$ErrorActionPreference = 'Stop'
$Backend = @($Backend | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = 'C:/home/git/spiral/deps/The-Spiral-Language/VS Code Plugin' }
$dotnet = "$env:LOCALAPPDATA\spiral-bin\toolchains\dotnet\dotnet.exe"
if (-not $Dll) { $Dll = "$env:LOCALAPPDATA\spiral-bin\bin\single-flight\SpiralCompiler\Release\net11.0\SpiralCompiler.dll" }
$identity = (Get-Content (Join-Path (Split-Path $Dll) 'build-identity.json') -Raw | ConvertFrom-Json).sourceSha16
$spiralExe = 'C:/home/git/spiral/workspace/target/release/spiral.exe'
$extension = @{ Rust = 'rs'; Fsharp = 'fsx'; Gleam = 'gleam'; C = 'c'; Zig = 'zig'; Lua = 'lua'; Python = 'py'; TypeScript = 'ts'; Pascal = 'pas'; Wasm = 'wat' }
$packageRoot = { param($dir) while ($dir -and -not ((Test-Path (Join-Path $dir 'package.spiproj')) -or (Test-Path (Join-Path $dir 'spiral.toml')))) { $dir = Split-Path $dir }; $dir }
$pkg = (Resolve-Path -LiteralPath $Package).Path
$src = (Resolve-Path -LiteralPath $File).Path
$owner = & $packageRoot (Split-Path $src)
if (-not $owner) { throw "inl-flip: $src is in no package" }
$work = Join-Path ([IO.Path]::GetTempPath()) "spiral-inl-flip-$PID"
New-Item -ItemType Directory -Force $work | Out-Null
$text = [IO.File]::ReadAllText($src)
$anchor = [regex]"(?m)^(:=|:~)(\s+\^)?\s+$([regex]::Escape($Name))(?![\w'])"
$hits = $anchor.Matches($text)
if ($hits.Count -ne 1) { throw "inl-flip: '$Name' must be defined exactly once at the top level of $src with := or :~, found $($hits.Count)" }
$from = $hits[0].Groups[1].Value
$to = if ($from -eq ':=') { ':~' } else { ':=' }
$flipped = $text.Substring(0, $hits[0].Index) + $to + $text.Substring($hits[0].Index + 2)
function New-Arm([string]$arm, [string]$body) {
    $root = Join-Path $work $arm
    $measured = Join-Path $root 'pkg'
    Copy-Item -LiteralPath $pkg $measured -Recurse
    if ($owner -eq $pkg) {
        [IO.File]::WriteAllText((Join-Path $measured $src.Substring($pkg.Length + 1)), $body)
    }
    else {
        $deps = Join-Path $root 'deps'
        $copy = Join-Path $deps (Split-Path $owner -Leaf)
        New-Item -ItemType Directory -Force $deps | Out-Null
        Copy-Item -LiteralPath $owner $copy -Recurse
        [IO.File]::WriteAllText((Join-Path $copy $src.Substring($owner.Length + 1)), $body)
        $manifest = Join-Path $measured 'package.spiproj'
        if (-not (Test-Path $manifest)) { throw "inl-flip: the measured package needs a package.spiproj with a packageDir line to point at the flipped copy of $owner" }
        $m = [IO.File]::ReadAllText($manifest)
        if ($m -notmatch '(?m)^packageDir:') { throw "inl-flip: $manifest has no packageDir line, so the flipped copy of $owner cannot replace the original" }
        [IO.File]::WriteAllText($manifest, ($m -replace '(?m)^packageDir:.*$', "packageDir: $($deps.Replace('\', '/'))"))
    }
    $measured
}
if ($InPlace) {
    if ($env:SPIRAL_INL_FLIP_IN_PLACE -ne '1') { throw 'inl-flip: -InPlace rewrites the definition file between runs; set SPIRAL_INL_FLIP_IN_PLACE=1 to confirm the tree is a disposable copy' }
    $arms = [ordered]@{ A = $pkg; B = $pkg }
}
else { $arms = [ordered]@{ A = New-Arm 'A' $text; B = New-Arm 'B' $flipped } }
$bodies = @{ A = $text; B = $flipped }
$outDir = @{ A = (Join-Path $work 'out-A'); B = (Join-Path $work 'out-B') }
$outDir.Values | ForEach-Object { New-Item -ItemType Directory -Force $_ | Out-Null }
$sourceHash = (Get-FileHash -LiteralPath $src).Hash
foreach ($b in $Backend) { if (-not $extension[$b]) { throw "inl-flip: no output extension known for backend $b" } }
$runs = [Collections.Generic.List[object]]::new()
try {
for ($round = 1; $round -le [Math]::Max(1, $Repeat); $round++) {
    $order = if ($round % 2 -eq 1) { @('A', 'B') } else { @('B', 'A') }
    foreach ($arm in $order) {
        foreach ($b in $Backend) {
            $output = Join-Path $outDir[$arm] "out.$($extension[$b])"
            if ($InPlace) { [IO.File]::WriteAllText($src, $bodies[$arm]) }
            Push-Location $arms[$arm]
            $w = [Diagnostics.Stopwatch]::StartNew()
            & $dotnet $Dll --backend $b $Entry $output *> (Join-Path $outDir[$arm] "compile-$b.log")
            $compileExit = $LASTEXITCODE
            $compileSeconds = $w.Elapsed.TotalSeconds
            if ($compileExit -ne 0) { Get-Content (Join-Path $outDir[$arm] "compile-$b.log") -Tail 8 -ErrorAction SilentlyContinue | ForEach-Object { "inl-flip compile $arm round $round | $_" } }
            Pop-Location
            $nativeExit = $null; $nativeSeconds = $null
            if ($Native -and $b -eq 'Rust' -and $compileExit -eq 0) {
                $w = [Diagnostics.Stopwatch]::StartNew()
                & $spiralExe rust --rs-path $output *> (Join-Path $outDir[$arm] 'native.log')
                $nativeExit = $LASTEXITCODE
                $nativeSeconds = $w.Elapsed.TotalSeconds
                if ($nativeExit -ne 0) { Get-Content (Join-Path $outDir[$arm] 'native.log') -Tail 12 -ErrorAction SilentlyContinue | ForEach-Object { "inl-flip native $arm round $round | $_" } }
            }
            $runs.Add([pscustomobject]@{ arm = $arm; backend = $b; compile_exit = $compileExit; compile_s = $compileSeconds; output_bytes = $(if (Test-Path $output) { (Get-Item $output).Length } else { -1 }); native_exit = $nativeExit; native_s = $nativeSeconds })
        }
    }
}
}
finally {
    if ($InPlace) {
        [IO.File]::WriteAllText($src, $text)
        if ((Get-FileHash -LiteralPath $src).Hash -ne $sourceHash) { Write-Warning "inl-flip: $src did not restore to its original hash" }
    }
}
$rows = [Collections.Generic.List[object]]::new()
foreach ($arm in 'A', 'B') {
    foreach ($b in $Backend) {
        $mine = @($runs | Where-Object { $_.arm -eq $arm -and $_.backend -eq $b })
        $timedNative = @($mine | Where-Object { $null -ne $_.native_s })
        $rows.Add([pscustomobject]@{
            name = $Name; arm = $arm; form = $(if ($arm -eq 'A') { $from } else { $to }); backend = $b
            compile_exit = ($mine | Measure-Object compile_exit -Maximum).Maximum
            compile_s = [Math]::Round(($mine | Measure-Object compile_s -Minimum).Minimum, 2)
            output_bytes = $mine[-1].output_bytes
            native_exit = $(if ($timedNative.Count) { ($timedNative | Measure-Object native_exit -Maximum).Maximum } else { '' })
            native_s = $(if ($timedNative.Count) { [Math]::Round(($timedNative | Measure-Object native_s -Minimum).Minimum, 2) } else { '' })
        })
    }
}
$header = "name`tarm`tform`tbackend`tcompile_exit`tcompile_s`toutput_bytes`tnative_exit`tnative_s`tcompiler"
$lines = @($header) + @($rows | ForEach-Object { "$($_.name)`t$($_.arm)`t$($_.form)`t$($_.backend)`t$($_.compile_exit)`t$($_.compile_s)`t$($_.output_bytes)`t$($_.native_exit)`t$($_.native_s)`t$identity" })
if ($Out) { [IO.File]::WriteAllLines($Out, [string[]]$lines) }
$lines
foreach ($b in $Backend) {
    $a = $rows | Where-Object { $_.arm -eq 'A' -and $_.backend -eq $b }
    $f = $rows | Where-Object { $_.arm -eq 'B' -and $_.backend -eq $b }
    "inl-flip $Name $b $from->$to best of $([Math]::Max(1, $Repeat)) alternating rounds: compile $($a.compile_s)s->$($f.compile_s)s output $($a.output_bytes)->$($f.output_bytes) bytes$(if ($Native -and $b -eq 'Rust') { " native $($a.native_s)s->$($f.native_s)s exit $($a.native_exit)->$($f.native_exit)" })"
}
Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
