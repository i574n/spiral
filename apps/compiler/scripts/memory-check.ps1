param(
    [int]$Cycles = 8,
    [int]$WarmCycles = 2,
    [string[]]$Backend = @('C', 'Rust', 'Gleam', 'Lua', 'Fsharp', 'Pascal', 'Zig'),
    [string]$SampleFilter = '^frontier_',
    [double]$MaxRetainedMbPerCompile = 0.2,
    [double]$MaxRssMbPerCompile = 0.2,
    [double]$PlantMbPerCompile = 0.5,
    [string[]]$Arms = @('gen0_64m', 'plain', 'defaultgc'),
    [string]$Dll = $env:SPIRAL_COMPILER_DLL,
    [string]$OutDir,
    [int]$TimeoutSec = 60,
    [int]$TopTypes = 8
)
. $PSScriptRoot/env.ps1
$Arms = @($Arms -split ',' | ForEach-Object { $_.Trim() } | Where-Object { $_ })
$known = 'plain', 'conserve', 'gen0_64m', 'defaultgc', 'workstation', 'oneheap', 'hardlimit', 'hard768', 'hard1g', 'recycle900', 'planted'
$bad = @($Arms | Where-Object { $_ -notin $known })
if ($bad) { throw ('unknown arm: ' + ($bad -join ', ') + ' (known: ' + ($known -join ', ') + ')') }
$dotnet = Resolve-SpiralDotnet
if (-not $Dll) { $Dll = Get-SpiralCompilerDll 'single-flight' 'Release' }
if (-not (Test-Path $Dll)) { throw "compiler not found: $Dll" }
if ($WarmCycles -lt 1 -or $Cycles -lt $WarmCycles + 3) { throw "need -Cycles at least -WarmCycles + 3 (got $Cycles, $WarmCycles)" }
$cache = Get-SpiralCacheDir
if (-not $OutDir) { $OutDir = Join-Path $cache "memory-check/$(Get-Date -Format yyyyMMdd-HHmmss)" }
New-Item -ItemType Directory -Force $OutDir | Out-Null
$env:DOTNET_ROOT = Split-Path $dotnet
$env:SPIRAL_WORKSPACE_ROOT = $BundleRoot
$env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir

$tools = Join-Path $cache 'tools'
$gcdump = Join-Path $tools ('dotnet-gcdump' + $(if ($IsWindows) { '.exe' } else { '' }))
if (-not (Test-Path $gcdump)) { & $dotnet tool install dotnet-gcdump --tool-path $tools | Out-Null }
if (-not (Test-Path $gcdump)) { throw "could not install dotnet-gcdump into $tools" }
$counters = Join-Path $tools ('dotnet-counters' + $(if ($IsWindows) { '.exe' } else { '' }))
if (-not (Test-Path $counters)) { & $dotnet tool install dotnet-counters --tool-path $tools | Out-Null }

function Get-SharedLineCount([string] $path) {
    try {
        $stream = [IO.FileStream]::new($path, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete)
        try {
            $reader = [IO.StreamReader]::new($stream)
            $n = 0
            while ($null -ne $reader.ReadLine()) { $n++ }
            $n
        } finally { $stream.Dispose() }
    } catch [IO.IOException] { -1 }
}
function Get-ProcessDetail([Diagnostics.Process]$p, [string]$dir, [int]$cycle) {
    $anon = $null; $file = $null
    $status = "/proc/$($p.Id)/status"
    if (Test-Path $status) {
        foreach ($l in [IO.File]::ReadAllLines($status)) {
            if ($l -match '^RssAnon:\s+(\d+) kB') { $anon = [Math]::Round([int64]$Matches[1] / 1024, 1) }
            elseif ($l -match '^RssFile:\s+(\d+) kB') { $file = [Math]::Round([int64]$Matches[1] / 1024, 1) }
        }
    }
    $committed = $null
    if (Test-Path $counters) {
        $csv = Join-Path $dir "counters-c$cycle.csv"
        $null = & $counters collect -p $p.Id --counters System.Runtime --format csv -o $csv --duration 00:00:04 2>&1
        if (Test-Path $csv) {
            $row = Get-Content $csv | Where-Object { $_ -match 'Committed' } | Select-Object -Last 1
            if ($row) { $committed = [Math]::Round([double](($row -split ',')[-1]), 1) }
        }
    }
    $p.Refresh()
    if ($p.HasExited) { return $null }
    [pscustomobject]@{ Threads = $p.Threads.Count; AnonMb = $anon; FileMb = $file; CommittedMb = $committed }
}

$extension = @{ Fsharp = 'fsx'; C = 'c'; Rust = 'rs'; Pascal = 'pas'; Zig = 'zig'; Gleam = 'gleam'; Lua = 'lua'; Wasm = 'wat'; Kotlin = 'kt'; Swift = 'swift'; Lean = 'lean'; Bend = 'bend'; TypeScript = 'ts' }
$unknown = @($Backend | Where-Object { -not $extension.ContainsKey($_) })
if ($unknown) { throw "unknown backend: $($unknown -join ', ')" }
$samplesRoot = Join-Path $BundleRoot 'samples'
$sources = @(Get-ChildItem $samplesRoot -Directory | Where-Object { $_.Name -match $SampleFilter -and (Test-Path (Join-Path $_.FullName 'main.spi')) } | Sort-Object Name | ForEach-Object {
    $dir = $_.FullName
    $backends = @($Backend | Where-Object { Test-Path (Join-Path $dir "main.$($extension[$_])") })
    if ($backends) { [pscustomobject]@{ Name = $_.Name; Path = $dir; Backends = $backends } }
})
if (-not $sources) { throw "no samples match $SampleFilter with a committed output for $($Backend -join ',')" }
$plainPerCycle = ($sources | ForEach-Object { $_.Backends.Count } | Measure-Object -Sum).Sum

$plantLines = 1024
$plantPad = 'a' * 1000
$plantSource = (@(':= main () : i32 =') + (1..$plantLines | ForEach-Object { "    `$`"/* $_ $plantPad */`" : ()" }) + '    0') -join "`n"
$plantCopies = [int][Math]::Ceiling($PlantMbPerCompile * $plainPerCycle / (2 * $plantLines * 1012 / 1MB))

function Get-HeapReport([string]$dump) {
    $lines = @(& $gcdump report $dump 2>&1 | ForEach-Object { "$_" })
    $heap = -1L
    $types = @{}
    foreach ($line in $lines) {
        if ($line -match '^\s*([\d,]+)\s+GC Heap bytes') { $heap = [int64]($Matches[1] -replace ',', '') }
        elseif ($line -match '^\s*([\d,]+)\s+([\d,]+)\s+(.+?)(\s+\(Bytes > [\d,]+K?\))?\s+\[[^\]]+\]\s*$') {
            $types[$Matches[3]] = ($types[$Matches[3]] ?? 0L) + [int64]($Matches[1] -replace ',', '')
        }
    }
    [pscustomobject]@{ Heap = $heap; Types = $types }
}

function Get-Slope([double[]]$x, [double[]]$y) {
    $n = $x.Count
    $mx = ($x | Measure-Object -Average).Average
    $my = ($y | Measure-Object -Average).Average
    $num = 0.0; $den = 0.0
    for ($i = 0; $i -lt $n; $i++) { $num += ($x[$i] - $mx) * ($y[$i] - $my); $den += ($x[$i] - $mx) * ($x[$i] - $mx) }
    if ($den -eq 0) { 0.0 } else { $num / $den }
}

function Invoke-Arm([string]$arm, [bool]$planted) {
    $armDir = Join-Path $OutDir $arm
    New-Item -ItemType Directory -Force $armDir | Out-Null
    $copies = [Collections.Generic.List[string]]::new()
    $plantBytes = 0L
    $jobs = [Collections.Generic.List[string]]::new()
    try {
        for ($k = 1; $k -le $Cycles; $k++) {
            foreach ($s in $sources) {
                $copy = Join-Path $samplesRoot "memcheck_$($arm)_c$($k)_$($s.Name)"
                Remove-Item -Recurse -Force $copy -ErrorAction Ignore
                Copy-Item -Recurse $s.Path $copy
                $copies.Add($copy)
                foreach ($b in $s.Backends) { $jobs.Add("c$k|$($s.Name)|$b`t$b`t$(Join-Path $copy 'main.spi')`t$(Join-Path $copy "main.$($extension[$b])")`t$($TimeoutSec * 1000)") }
            }
            if ($planted) {
                for ($j = 1; $j -le $plantCopies; $j++) {
                    $copy = Join-Path $samplesRoot "memcheck_$($arm)_c$($k)_plant$j"
                    Remove-Item -Recurse -Force $copy -ErrorAction Ignore
                    New-Item -ItemType Directory -Force $copy | Out-Null
                    [IO.File]::WriteAllText((Join-Path $copy 'main.spi'), "$plantSource`n")
                    [IO.File]::WriteAllText((Join-Path $copy 'spiral.toml'), (ConvertTo-SpiralToml ([pscustomobject]@{ PackageDir = ''; Packages = @('|core-'); Modules = @('main') })))
                    $copies.Add($copy)
                    $jobs.Add("c$k|plant$j|C`tC`t$(Join-Path $copy 'main.spi')`t$(Join-Path $copy 'main.c')`t$($TimeoutSec * 1000)")
                }
            }
        }
        $perCycle = $jobs.Count / $Cycles
        $jobsPath = Join-Path $armDir 'jobs.tsv'
        $resultsPath = Join-Path $armDir 'results.tsv'
        [IO.File]::WriteAllLines($jobsPath, $jobs)
        Remove-Item $resultsPath -ErrorAction Ignore
        $env:DOTNET_GCgen0size = switch ($arm) { 'defaultgc' { $null } 'gen0_64m' { '0x4000000' } default { '0x10000000' } }
        $env:DOTNET_GCConserveMemory = if ($arm -eq 'conserve') { '9' } else { $null }
        $env:SPIRAL_GEN0_REEXEC = if ($arm -eq 'defaultgc') { '0' } else { $null }
        if ($arm -in 'workstation', 'oneheap', 'hardlimit', 'hard768', 'hard1g', 'recycle900') { $env:DOTNET_GCgen0size = '0x4000000' }
        $env:SPIRAL_BATCH_RECYCLE_RSS_MB = if ($arm -eq 'recycle900') { '900' } else { $null }
        $env:DOTNET_gcServer = if ($arm -eq 'workstation') { '0' } else { $null }
        $env:DOTNET_GCHeapCount = if ($arm -eq 'oneheap') { '1' } else { $null }
        $env:DOTNET_GCHeapHardLimit = switch ($arm) { 'hardlimit' { '0x60000000' } 'hard1g' { '0x40000000' } 'hard768' { '0x30000000' } default { $null } }
        $process = Start-Process -FilePath $dotnet -ArgumentList $Dll, '--batch', $jobsPath, $resultsPath -PassThru -NoNewWindow -WorkingDirectory $BundleRoot `
            -RedirectStandardOutput (Join-Path $armDir 'compiler.out') -RedirectStandardError (Join-Path $armDir 'compiler.err')
        $rss = [Collections.Generic.List[string]]::new()
        $points = [Collections.Generic.List[object]]::new()
        $started = [Diagnostics.Stopwatch]::StartNew()
        $next = 1
        $deadline = [DateTime]::UtcNow.AddSeconds($jobs.Count * $TimeoutSec + 600)
        $restarts = 0
        $maxRss = 0.0
        $done = 0
        while ([DateTime]::UtcNow -lt $deadline) {
            $count = if (Test-Path $resultsPath) { Get-SharedLineCount $resultsPath } else { 0 }
            $done = if ($count -ge 0) { $count } else { $done }
            if ($process.HasExited) {
                $process.WaitForExit()
                if ($process.ExitCode -eq 4 -and $done -lt $jobs.Count) {
                    $restarts++
                    $restPath = Join-Path $armDir "jobs-rest$restarts.tsv"
                    [IO.File]::WriteAllLines($restPath, @($jobs | Select-Object -Skip $done))
                    $process = Start-Process -FilePath $dotnet -ArgumentList $Dll, '--batch', $restPath, $resultsPath -PassThru -NoNewWindow -WorkingDirectory $BundleRoot -RedirectStandardOutput (Join-Path $armDir "compiler-$restarts.out") -RedirectStandardError (Join-Path $armDir "compiler-$restarts.err")
                    continue
                }
                break
            }
            $process.Refresh()
            $maxRss = [Math]::Max($maxRss, $process.WorkingSet64 / 1MB)
            $rss.Add("$([int]$started.Elapsed.TotalSeconds)`t$done`t$([Math]::Round($process.WorkingSet64 / 1MB, 1))")
            if ($next -le $Cycles - 1 -and $done -ge $next * $perCycle) {
                $dump = Join-Path $armDir "c$next.gcdump"
                $null = & $gcdump collect -p $process.Id -o $dump 2>&1
                $process.Refresh()
                if ($process.HasExited) { Write-Host "  $arm cycle $next checkpoint skipped: compiler exited during the dump (recycle)"; continue }
                $report = Get-HeapReport $dump
                $detail = $null
                try { $detail = Get-ProcessDetail $process $armDir $next } catch { $detail = $null }
                if ($null -eq $detail -or $report.Heap -lt 0) { Write-Host "  $arm cycle $next checkpoint skipped: compiler exited during the sample (recycle)"; continue }
                $points.Add([pscustomobject]@{ Cycle = $next; Done = $done; HeapMb = [Math]::Round($report.Heap / 1MB, 2); RssMb = [Math]::Round($process.WorkingSet64 / 1MB, 1); Threads = $detail.Threads; AnonMb = $detail.AnonMb; FileMb = $detail.FileMb; CommittedMb = $detail.CommittedMb; Types = $report.Types })
                Write-Host "  $arm cycle $next done=$done heap=$([Math]::Round($report.Heap / 1MB, 1))MB rss=$([Math]::Round($process.WorkingSet64 / 1MB, 1))MB threads=$($detail.Threads) anon=$($detail.AnonMb) file=$($detail.FileMb) gc_committed=$($detail.CommittedMb)"
                if ($next -gt 1 -and $next -lt $Cycles - 1) { Remove-Item $dump -ErrorAction Ignore }
                $next++
            }
            Start-Sleep -Milliseconds 250
        }
        if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force -ErrorAction Ignore; Write-Host "  $arm stopped at the deadline" }
        [IO.File]::WriteAllLines((Join-Path $armDir 'rss.tsv'), @("seconds`tdone`trss_mb") + $rss)
        $statuses = if (Test-Path $resultsPath) { @([IO.File]::ReadAllLines($resultsPath) | ForEach-Object { $_.Split("`t")[1] } | Group-Object | ForEach-Object { "$($_.Name)=$($_.Count)" }) } else { @() }
        if ($planted) { $plantBytes = (Get-ChildItem $samplesRoot -Directory -Filter "memcheck_$($arm)_c*_plant*" | ForEach-Object { Join-Path $_.FullName 'main.c' } | Where-Object { Test-Path $_ } | ForEach-Object { (Get-Item $_).Length } | Measure-Object -Sum).Sum }
        $measured = @($points | Where-Object Cycle -ge $WarmCycles)
        $slope = if ($measured.Count -ge 2) { Get-Slope ([double[]]@($measured.Done)) ([double[]]@($measured.HeapMb)) } else { [double]::NaN }
        $rssSlope = if ($measured.Count -ge 2) { Get-Slope ([double[]]@($measured.Done)) ([double[]]@($measured.RssMb)) } else { [double]::NaN }
        $growth = @()
        if ($measured.Count -ge 2) {
            $first = $measured[0].Types; $last = $measured[-1].Types
            $growth = @($last.Keys | ForEach-Object { [pscustomobject]@{ Type = $_; Mb = [Math]::Round((($last[$_]) - ($first[$_] ?? 0L)) / 1MB, 2) } } | Sort-Object Mb -Descending | Select-Object -First $TopTypes)
        }
        $points | Select-Object Cycle, Done, HeapMb, RssMb, Threads, AnonMb, FileMb, CommittedMb | ConvertTo-Csv -Delimiter "`t" -NoTypeInformation | Set-Content (Join-Path $armDir 'heap.tsv')
        [pscustomobject]@{
            Arm = $arm; Jobs = $jobs.Count; PerCycle = $perCycle; Exit = $process.ExitCode; Statuses = $statuses -join ' '
            Points = $points.Count; Slope = $slope; RssSlope = $rssSlope; Restarts = $restarts; MaxRssMb = [Math]::Round($maxRss, 1); Growth = $growth; MaxHeapMb = ($points | Measure-Object HeapMb -Maximum).Maximum
            PlantMbPerCompile = if ($planted -and $jobs.Count) { 2.0 * $plantBytes / $Cycles / 1MB / $perCycle } else { 0.0 }
        }
    }
    finally {
        foreach ($c in $copies) { Remove-Item -Recurse -Force $c -ErrorAction Ignore }
    }
}

Write-Host "== memory check | $($sources.Count) samples x $($Backend -join ',') = $plainPerCycle compiles per cycle | $Cycles cycles, warm $WarmCycles | arms $($Arms -join ',') | limits heap $MaxRetainedMbPerCompile, rss $MaxRssMbPerCompile MB per compile | $Dll | $OutDir"
$results = [ordered]@{}
foreach ($arm in $Arms) {
    $r = Invoke-Arm $arm ($arm -eq 'planted')
    $results[$arm] = $r
    Write-Host ("MEMCHECK {0} jobs={1} exit={2} [{3}] checkpoints={4} heap_mb_per_compile={5:N4} rss_mb_per_compile={6:N4} max_rss_mb={8} restarts={9}{7}" -f $r.Arm, $r.Jobs, $r.Exit, $r.Statuses, $r.Points, $r.Slope, $r.RssSlope, $(if ($r.PlantMbPerCompile) { (" planted_nominal={0:N4}" -f $r.PlantMbPerCompile) } else { '' }), $r.MaxRssMb, $r.Restarts)
    foreach ($g in $r.Growth) { Write-Host ("    {0,10:N2} MB  {1}" -f $g.Mb, $g.Type) }
}
$verdict = 'GREEN'
$reasons = [Collections.Generic.List[string]]::new()
foreach ($arm in @($results.Keys | Where-Object { $_ -ne 'planted' })) {
    $r = $results[$arm]
    if ([double]::IsNaN($r.Slope) -or $r.Points -lt $Cycles - 1) { $verdict = 'UNTRUSTED'; $reasons.Add("$arm incomplete (exit $($r.Exit), $($r.Points) of $($Cycles - 1) checkpoints)"); continue }
    if ($r.MaxHeapMb -lt 20) { $verdict = 'UNTRUSTED'; $reasons.Add(("{0}: the measured process held at most {1:N1} MB of live heap, so it is not the process that compiled (a re-exec parent?)" -f $arm, $r.MaxHeapMb)); continue }
    $bad = @()
    if ($r.Slope -gt $MaxRetainedMbPerCompile) { $bad += ("heap {0:N3}" -f $r.Slope) }
    if ($r.RssSlope -gt $MaxRssMbPerCompile) { $bad += ("rss {0:N3}" -f $r.RssSlope) }
    if ($bad) { if ($verdict -ne 'UNTRUSTED') { $verdict = 'RED' }; $reasons.Add("$arm grows $($bad -join ', ') MB per compile") }
    else { $reasons.Add(("{0} flat: heap {1:N3}, rss {2:N3} MB per compile" -f $arm, $r.Slope, $r.RssSlope)) }
}
if ($results.Contains('planted')) {
    $p = $results.planted
    $reasons.Add(("planted (report only): heap {0:N3} rss {1:N3} vs nominal {2:N3} MB per compile" -f $p.Slope, $p.RssSlope, $p.PlantMbPerCompile))
}
Write-Host "MEMCHECK-VERDICT $verdict | $($reasons -join ' | ') | $OutDir"
exit $(switch ($verdict) { 'GREEN' { 0 } 'RED' { 1 } default { 2 } })