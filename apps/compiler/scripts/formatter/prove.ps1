param([switch]$Apply, [Parameter(Mandatory, ValueFromRemainingArguments)][string[]]$Paths)
$ErrorActionPreference = 'Stop'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = 'C:/home/git/spiral/deps/The-Spiral-Language/VS Code Plugin' }
$dotnet = "$env:LOCALAPPDATA\spiral-bin\toolchains\dotnet\dotnet.exe"
$bin = "$env:LOCALAPPDATA\spiral-bin\bin\single-flight\SpiralCompiler\Release\net11.0"
$dll = "$bin\SpiralCompiler.dll"
$identity = (Get-Content "$bin\build-identity.json" -Raw | ConvertFrom-Json).sourceSha16
$work = Join-Path ([IO.Path]::GetTempPath()) "spiral-format-prove-$PID"
$sha = { param($file) (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.Substring(0, 16) }
$headers = { param($file) @(Get-Content -LiteralPath $file | ForEach-Object { $_.Trim() } | Where-Object { $_.StartsWith('///>') -or $_.StartsWith('///-') }) -join "`n" }
$files = @($Paths | ForEach-Object { if (Test-Path -LiteralPath $_ -PathType Container) { Get-ChildItem -LiteralPath $_ -Recurse -File -Include '*.spi', '*.spir' | ForEach-Object FullName } else { (Resolve-Path -LiteralPath $_).Path } } | Sort-Object -Unique)
$isStore = { param($file) $file -match '[\\/]docs[\\/]backlog[\\/](state|history)[\\/]' -or (Test-Path -LiteralPath (Join-Path (Split-Path $file) 'agile.spi.lock')) }
$storeFiles = @($files | Where-Object { & $isStore $_ })
foreach ($s in $storeFiles) { "REFUSED $s $(& $sha $s): live-store (a backlog store written under a lock by rig agile; never formatted or rewritten); file left as written" }
$files = @($files | Where-Object { -not (& $isStore $_) })
New-Item -ItemType Directory -Force "$work\copy" | Out-Null
$entries = @(for ($i = 0; $i -lt $files.Count; $i++) {
    $name = Split-Path $files[$i] -Leaf
    New-Item -ItemType Directory -Force "$work\copy\$i" | Out-Null
    Copy-Item -LiteralPath $files[$i] "$work\copy\$i\$name"
    [pscustomobject]@{ Source = $files[$i]; Rel = "$i/$name"; Copy = "$work\copy\$i\$name"; Census = "$work\census\files\$i\$name"; Weight = [Math]::Max(1.0, (Get-Item -LiteralPath $files[$i]).Length / 40000.0) }
})
$native = & (Join-Path $PSScriptRoot 'native.ps1')
if ($native -and $entries.Count) {
    $said = @(& $native --prove --apply @($entries.Copy) 2>&1 | ForEach-Object { "$_" })
    $tool = "formatter $(& $sha $native)"
    $refused = $storeFiles.Count
    foreach ($e in $entries) {
        $file = $e.Source
        $before = & $sha $file
        $line = $said | Where-Object { $_ -match '^(ALREADY-FORMATTED|LAYOUT-ONLY|REFUSED) ' -and $_.Contains($e.Copy) } | Select-Object -First 1
        if (-not $line) { $refused++; "REFUSED $file ${before}: no-verdict ($tool); file left as written"; continue }
        if ($line.StartsWith('REFUSED')) {
            $refused++
            "REFUSED $file ${before}: $($line.Substring($line.IndexOf($e.Copy) + $e.Copy.Length + 2)); file left as written, so a reformat here needs a re-check"
            continue
        }
        if ($line.StartsWith('ALREADY-FORMATTED')) { "ALREADY-FORMATTED $file $before"; continue }
        if ($Apply) { [IO.File]::WriteAllBytes($file, [IO.File]::ReadAllBytes($e.Copy)) }
        "LAYOUT-ONLY $file $before -> $(& $sha $e.Copy) parse-same comments-same headers-same idempotent $tool$(if (-not $Apply) { ' (check only, not written)' })"
    }
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    exit $(if ($refused -gt 0) { 1 } else { 0 })
}
$concurrent = [Math]::Max(1, [Environment]::ProcessorCount - 2)
$timeScale = if ($env:SPIRAL_PROVE_TIME_SCALE -as [double]) { [double]$env:SPIRAL_PROVE_TIME_SCALE } else { 1.0 }
$env:SPIRAL_FORMAT_PARALLEL = '1'
$timedOut = @{}
$exitFailed = @{}
function Invoke-Shards([object[]]$shards, [scriptblock]$argsOf, [int]$perFile) {
    $queue = [Collections.Generic.Queue[object]]::new(); $shards | ForEach-Object { $queue.Enqueue($_) }
    $running = [Collections.Generic.List[object]]::new()
    while ($queue.Count -gt 0 -or $running.Count -gt 0) {
        while ($running.Count -lt $concurrent -and $queue.Count -gt 0) {
            $s = $queue.Dequeue()
            $p = Start-Process $dotnet -ArgumentList (& $argsOf $s) -NoNewWindow -PassThru -RedirectStandardOutput "$work\$($s.Tag).out" -RedirectStandardError "$work\$($s.Tag).err"
            $running.Add([pscustomobject]@{ Process = $p; Shard = $s; Started = Get-Date; Budget = (60 + $perFile * ($s.Entries | Measure-Object Weight -Sum).Sum) * $timeScale })
        }
        Start-Sleep -Milliseconds 300
        foreach ($r in @($running)) {
            if ($r.Process.HasExited) {
                $running.Remove($r) | Out-Null
                $code = $r.Process.ExitCode
                if ($code -ne 0 -and $code -ne 2) { foreach ($e in $r.Shard.Entries) { $exitFailed[$e.Rel] = $code } }
            }
            elseif (((Get-Date) - $r.Started).TotalSeconds -gt $r.Budget) {
                try { $r.Process.Kill($true) } catch {}
                $running.Remove($r) | Out-Null
                foreach ($e in $r.Shard.Entries) { $timedOut[$e.Rel] = $r.Budget }
            }
        }
    }
}
$size = [Math]::Max(1, [Math]::Min(10, [Math]::Ceiling($entries.Count / $concurrent)))
$shards = for ($start = 0; $start -lt $entries.Count; $start += $size) { [pscustomobject]@{ Tag = "s$start"; Entries = @($entries[$start..([Math]::Min($entries.Count, $start + $size) - 1)]) } }
New-Item -ItemType Directory -Force "$work\pad" | Out-Null
[IO.File]::WriteAllText("$work\pad\pad.spi", ":= pad () : i32 = 0`n")
Invoke-Shards $shards { param($s) "`"$dll`" format " + (($s.Entries | ForEach-Object { "`"$($_.Copy)`"" }) -join ' ') + " `"$work\pad\pad.spi`"" } 20
$formatLines = @(Get-ChildItem $work -Filter 's*.err' | ForEach-Object { Get-Content $_.FullName } | Where-Object { $_ -match '^format error: ' })
$formatErrors = @{}
foreach ($e in $entries) { $hits = @($formatLines | Where-Object { $_.Contains($e.Copy) }); if ($hits.Count -gt 0) { $formatErrors[$e.Rel] = $hits } }
foreach ($s in $shards) {
    [IO.File]::WriteAllLines("$work\$($s.Tag).tsv", [string[]]@($s.Entries | ForEach-Object { "files`t3`t$($_.Source)`t$($_.Rel)" }))
    $s | Add-Member CensusTag "c$($s.Tag)"
}
$census = @($shards | ForEach-Object { [pscustomobject]@{ Tag = $_.CensusTag; Entries = $_.Entries; Tsv = "$work\$($_.Tag).tsv"; List = "$work\$($_.Tag).list" } })
Invoke-Shards $census { param($s) "`"$dll`" format-corpus format --split-literals --list `"$($s.List)`" --out `"$work\census`" `"$($s.Tsv)`"" } 60
$listing = @($census | ForEach-Object { Get-Content $_.List -ErrorAction SilentlyContinue })
$refused = $storeFiles.Count
foreach ($e in $entries) {
    $file = $e.Source
    if ($timedOut.ContainsKey($e.Rel)) {
        $refused++
        "REFUSED $file $(& $sha $file): timeout (its shard ran past $([int]$timedOut[$e.Rel]) s; on a loaded box set SPIRAL_PROVE_TIME_SCALE, e.g. 3); file left as written"
        continue
    }
    if ($exitFailed.ContainsKey($e.Rel)) {
        $refused++
        "REFUSED $file $(& $sha $file): tool-exit-$($exitFailed[$e.Rel]) (format or census process failed, so nothing was proven); file left as written"
        continue
    }
    if ($formatErrors.ContainsKey($e.Rel)) {
        $refused++
        "REFUSED $file $(& $sha $file): does-not-parse ($($formatErrors[$e.Rel].Count) blocks); file left as written"
        $formatErrors[$e.Rel] | Select-Object -First 3 | ForEach-Object { "    $_" }
        continue
    }
    if (-not (Test-Path -LiteralPath $e.Census)) { $refused++; "REFUSED $file $(& $sha $file): no-census-output; file left as written"; continue }
    if ((& $sha $file) -eq (& $sha $e.Census)) { "ALREADY-FORMATTED $file $(& $sha $file)"; continue }
    $mine = @($listing | Where-Object { ($_ -split "`t")[0] -replace ':\d+$', '' -eq $e.Rel })
    $reasons = [Collections.Generic.List[string]]::new()
    if ($mine -match "`tparse-differs") { $reasons.Add('parse-differs') }
    if ($mine -match "`tcomments-differ") { $reasons.Add('comments-differ') }
    if ($mine -match "`tG1-not-idempotent") { $reasons.Add('not-idempotent') }
    if ((& $headers $file) -ne (& $headers $e.Census)) { $reasons.Add('cell-headers-moved') }
    if ($reasons.Count -gt 0) {
        $refused++
        "REFUSED $file $(& $sha $file): $($reasons -join ', '); file left as written, so a reformat here needs a re-check"
        $mine | Where-Object { $_ -notmatch 'G7-2' } | ForEach-Object { "    $_" }
        continue
    }
    $before = & $sha $file
    $after = & $sha $e.Census
    if ($Apply) { [IO.File]::WriteAllBytes($file, [IO.File]::ReadAllBytes($e.Census)) }
    "LAYOUT-ONLY $file $before -> $after parse-same comments-same headers-same idempotent compiler $identity$(if (-not $Apply) { ' (check only, not written)' })"
}
Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
if ($refused -gt 0) { exit 1 }
