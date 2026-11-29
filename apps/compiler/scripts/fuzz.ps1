param(
    [string]$OutDir = (Join-Path ([IO.Path]::GetTempPath()) 'spiral-fuzz'),
    [int]$Workers = 4,
    [int[]]$Sizes = @(8, 16, 24, 32),
    [int]$RoundSeeds = 200,
    [uint64]$FirstSeed = 1,
    [string[]]$Backends = @('C', 'Rust'),
    [datetime]$Until = (Get-Date).AddHours(1),
    [int]$RecycleMb = 1024,
    [string]$ReproDir = '',
    [int]$TimeoutMs = 60000,
    [int]$Rounds = 0,
    [switch]$Reduce
)
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
$dotnet = Resolve-SpiralDotnet
$dll = Get-SpiralCompilerDll 'single-flight'
$tools = Get-SpiralNativeTools
$libDir = (Resolve-Path (Join-Path $BundleRoot '../../lib')).Path -replace '\\', '/'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
if (-not $ReproDir) { $ReproDir = Join-Path $OutDir 'repros' }
$exeSuffix = if ($IsWindows) { '.exe' } else { '' }
$ext = @{ C = 'c'; Rust = 'rs'; Zig = 'zig'; Lua = 'lua' }
foreach ($b in $Backends) { if (-not $ext.ContainsKey($b)) { throw "fuzz: backend $b has no native runner here (C, Rust, Zig, Lua)" } }
New-Item -ItemType Directory -Force $OutDir, $ReproDir | Out-Null
$identity = Get-Content (Join-Path (Split-Path $dll) 'build-identity.json') -Raw | ConvertFrom-Json
"fuzz: compiler sourceSha16 $($identity.sourceSha16) hostSha16 $($identity.hostSha16); backends $($Backends -join ','); workers $Workers; until $($Until.ToString('yyyy-MM-dd HH:mm'))"

$spi = Join-Path $BundleRoot 'spi'
$proj = Join-Path $spi 'package.spiproj'
$projText = [IO.File]::ReadAllText($proj)
$driver = Join-Path $spi 'fuzz_round.spi'
[IO.File]::WriteAllText($driver, (@(
    ":< sm'_operators",
    '',
    ':= main () : i32 =',
    '    := root = ?= env::try_get_environment_variable "FUZZ_ROOT" ?| Some x => x | None => "."',
    '    := lib = ?= env::try_get_environment_variable "FUZZ_LIB" ?| Some x => x | None => "."',
    '    := size = env::number_or "FUZZ_SIZE" 8i32',
    '    := first = env::number_or "FUZZ_FIRST" 1u64',
    '    := count = env::number_or "FUZZ_COUNT" 1i32',
    '    fuzz_sweep::write_sweep root (fuzz_sweep::sweep lib size first count)'
) -join "`n") + "`n")
try {
    [IO.File]::WriteAllText($proj, $projText.TrimEnd("`n") + "`n    fuzz_round`n")
    $driverRs = Join-Path $OutDir 'fuzz_round.rs'
    Push-Location $spi
    $build = @(& $dotnet $dll --backend Rust fuzz_round.spi $driverRs 2>&1 | ForEach-Object { "$_" })
    $buildRc = $LASTEXITCODE
    Pop-Location
} finally {
    [IO.File]::WriteAllText($proj, $projText)
    Remove-Item $driver -ErrorAction Ignore
}
if ($buildRc -ne 0) { $build | Where-Object { $_ -match '\.spi:\d+:\d+:' } | Select-Object -First 8; throw "fuzz: the round driver did not compile (rc $buildRc)" }
$driverExe = Join-Path $OutDir "fuzz_round$exeSuffix"
& $tools.Rustc -O --edition 2021 -o $driverExe $driverRs 2>&1 | Out-Null
if (-not (Test-Path $driverExe)) { throw 'fuzz: rustc did not build the round driver' }

function Invoke-Native([string]$Backend, [string]$Source, [string]$Dir) {
    $exe = Join-Path $Dir "main_$($Backend.ToLower())$exeSuffix"
    $buildLog = Join-Path $Dir "$($Backend.ToLower()).build.log"
    switch ($Backend) {
        'C' { & $tools.CC -O1 -w -o $exe $Source -lm *> $buildLog }
        'Rust' { & $tools.Rustc -O --edition 2021 -o $exe $Source *> $buildLog }
        'Zig' { & $tools.Zig build-exe -O ReleaseFast "-femit-bin=$exe" $Source *> $buildLog }
        'Lua' { $exe = $null }
    }
    if ($Backend -ne 'Lua' -and -not (Test-Path $exe)) { return [pscustomobject]@{ Status = 'build-fail'; Exit = ''; Out = '' } }
    $psi = if ($Backend -eq 'Lua') { [Diagnostics.ProcessStartInfo]::new($tools.Lua) } else { [Diagnostics.ProcessStartInfo]::new($exe) }
    if ($Backend -eq 'Lua') { $psi.ArgumentList.Add($Source) }
    $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.UseShellExecute = $false
    $p = [Diagnostics.Process]::Start($psi)
    $out = $p.StandardOutput.ReadToEndAsync()
    if (-not $p.WaitForExit(20000)) { $p.Kill($true); return [pscustomobject]@{ Status = 'run-timeout'; Exit = ''; Out = '' } }
    [pscustomobject]@{ Status = 'ran'; Exit = $p.ExitCode; Out = $out.Result.Trim() }
}

$summary = Join-Path $OutDir 'verdicts.tsv'
if (-not (Test-Path $summary)) { "seed`tsize`tbackend`tcompile`tnative`tverdict`tdetail" | Set-Content $summary }
$seed = $FirstSeed
$round = 0
$totals = @{ agree = 0; disagree = 0; 'compile-error' = 0; 'build-fail' = 0; other = 0 }
while ((Get-Date) -lt $Until -and ($Rounds -le 0 -or $round -lt $Rounds)) {
    $round++
    $size = $Sizes[($round - 1) % $Sizes.Count]
    $roundDir = Join-Path $OutDir "round$round"
    New-Item -ItemType Directory -Force $roundDir | Out-Null
    $env:FUZZ_ROOT = $roundDir -replace '\\', '/'; $env:FUZZ_LIB = $libDir; $env:FUZZ_SIZE = "$size"; $env:FUZZ_FIRST = "$seed"; $env:FUZZ_COUNT = "$RoundSeeds"
    & $driverExe | Out-Null
    $seedDirs = @(Get-ChildItem $roundDir -Directory | Sort-Object { [uint64]($_.Name -replace '^seed', '') })
    $jobs = foreach ($d in $seedDirs) { foreach ($b in $Backends) { "$($d.Name)-$b`t$b`t$($d.FullName)/main.spi`t$($d.FullName)/main.$($ext[$b])`t$TimeoutMs" -replace '\\', '/' } }
    $chunks = @{}; for ($i = 0; $i -lt $jobs.Count; $i++) { $w = $i % $Workers; if (-not $chunks.ContainsKey($w)) { $chunks[$w] = [Collections.Generic.List[string]]::new() }; $chunks[$w].Add($jobs[$i]) }
    $procs = foreach ($w in $chunks.Keys) {
        $jobFile = Join-Path $roundDir "jobs$w.tsv"; $resFile = Join-Path $roundDir "results$w.tsv"
        [IO.File]::WriteAllLines($jobFile, [string[]]$chunks[$w])
        [pscustomobject]@{ Jobs = $chunks[$w]; JobFile = $jobFile; Results = $resFile; Restarts = 0; Process = $null }
    }
    $env:SPIRAL_BATCH_RECYCLE_RSS_MB = "$RecycleMb"
    foreach ($pr in $procs) { $pr.Process = Start-Process -FilePath $dotnet -ArgumentList $dll, '--batch', $pr.JobFile, $pr.Results -WorkingDirectory $BundleRoot -PassThru -NoNewWindow -RedirectStandardOutput (Join-Path $roundDir "w$($procs.IndexOf($pr)).out") -RedirectStandardError (Join-Path $roundDir "w$($procs.IndexOf($pr)).err") }
    do {
        Start-Sleep -Milliseconds 500
        foreach ($pr in $procs) {
            if ($pr.Process -and $pr.Process.HasExited) {
                $done = if (Test-Path $pr.Results) { @([IO.File]::ReadAllLines($pr.Results)).Count } else { 0 }
                if (($pr.Process.ExitCode -eq 4 -or $pr.Process.ExitCode -eq 3) -and $done -lt $pr.Jobs.Count) {
                    $pr.Restarts++
                    $rest = Join-Path $roundDir "rest$($procs.IndexOf($pr))_$($pr.Restarts).tsv"
                    [IO.File]::WriteAllLines($rest, [string[]]($pr.Jobs | Select-Object -Skip $done))
                    $pr.Process = Start-Process -FilePath $dotnet -ArgumentList $dll, '--batch', $rest, $pr.Results -WorkingDirectory $BundleRoot -PassThru -NoNewWindow -RedirectStandardOutput (Join-Path $roundDir "r$($pr.Restarts).out") -RedirectStandardError (Join-Path $roundDir "r$($pr.Restarts).err")
                } else { $pr.Process = $null }
            }
        }
    } while (@($procs | Where-Object { $_.Process }).Count -gt 0)
    $compiled = @{}
    $messages = @{}
    foreach ($pr in $procs) { if (Test-Path $pr.Results) { foreach ($l in [IO.File]::ReadAllLines($pr.Results)) { $p = $l -split "`t"; if ($p.Count -ge 2) { $compiled[$p[0]] = $p[1]; if ($p.Count -ge 4) { $messages[$p[0]] = $p[3] } } } } }
    $rows = [Collections.Generic.List[string]]::new()
    $toReduce = [Collections.Generic.List[object]]::new()
    foreach ($d in $seedDirs) {
        $expected = Get-Content (Join-Path $d.FullName 'expected.json') -Raw | ConvertFrom-Json
        $keep = $false
        foreach ($b in $Backends) {
            $status = $compiled["$($d.Name)-$b"]
            $native = ''; $verdict = ''; $detail = ''
            if ($status -ne 'ok') {
                $message = "$($messages["$($d.Name)-$b"])" -replace "[`t`r`n]", ' '
                $verdict = 'compile-error'; $detail = "compile $status $($message.Substring(0, [Math]::Min(300, $message.Length)))".TrimEnd(); $keep = $true
            }
            else {
                $r = Invoke-Native $b (Join-Path $d.FullName "main.$($ext[$b])") $d.FullName
                $native = $r.Status
                if ($r.Status -ne 'ran') { $verdict = $r.Status; $keep = $true }
                elseif ("$($r.Out)" -eq "$($expected.checksum)" -and [int]$r.Exit -eq [int]$expected.exit) { $verdict = 'agree' }
                else { $verdict = 'disagree'; $detail = "got out=$($r.Out) exit=$($r.Exit) want out=$($expected.checksum) exit=$($expected.exit)"; $keep = $true }
            }
            $rows.Add("$($expected.seed)`t$size`t$b`t$status`t$native`t$verdict`t$detail")
            if ($totals.ContainsKey($verdict)) { $totals[$verdict]++ } else { $totals.other++ }
            if ($Reduce -and $verdict -ne 'agree') { $toReduce.Add([pscustomobject]@{ Dir = (Join-Path $ReproDir "size$size-$($d.Name)"); Backend = $b }) }
        }
        if ($keep) { Copy-Item -Recurse -Force $d.FullName (Join-Path $ReproDir "size$size-$($d.Name)") }
    }
    Add-Content $summary $rows
    foreach ($r in $toReduce) {
        $oracle = if ($r.Backend -eq 'C') { 'Rust' } else { 'C' }
        $red = @(& (Join-Path $PSScriptRoot 'fuzz-reduce.ps1') -Repro $r.Dir -Backend $r.Backend -Oracle $oracle -Promote 2>&1 | ForEach-Object { "$_" })
        "fuzz: reduce $(Split-Path $r.Dir -Leaf) $($r.Backend): $(($red | Where-Object { $_ -match 'DONE|promoted|already holds|nothing to reduce' }) -join ' | ')"
    }
    Remove-Item -Recurse -Force $roundDir -ErrorAction Ignore
    $seed += [uint64]$RoundSeeds
    "fuzz: round $round size $size seeds $($seedDirs.Count) restarts $(($procs | Measure-Object Restarts -Sum).Sum) totals agree $($totals.agree) disagree $($totals.disagree) compile-error $($totals['compile-error']) build-fail $($totals['build-fail']) other $($totals.other)"
}
"fuzz: DONE rounds $round next seed $seed; verdicts $summary; repros $(@(Get-ChildItem $ReproDir -Directory -ErrorAction Ignore).Count) in $ReproDir"
