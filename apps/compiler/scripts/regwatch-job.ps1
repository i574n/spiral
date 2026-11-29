$m = '{mirror}'; $st = '{stage}'
$sp = "$m/spiral"
$c = "$sp/apps/compiler"
$cacheRoot = $env:XDG_CACHE_HOME ?? (Join-Path $HOME '.cache')
Copy-Item "$st/spiral_compiler.fs" "$c/spiral_compiler.fs" -Force
"=== arm B core $((Get-FileHash "$c/spiral_compiler.fs").Hash.Substring(0,12)); arm A = installed $((Get-FileHash "$cacheRoot/spiral-bin/bin/single-flight/SpiralCompiler/Release/net11.0/SpiralCompilerCore.dll").Hash.Substring(0,12)) mem_available_mb $([int]((Get-Content /proc/meminfo | Select-String '^MemAvailable:\s+(\d+)').Matches.Groups[1].Value / 1024))"
$build = @(pwsh -NoProfile -NonInteractive -File "$c/scripts/build-candidate.ps1" -Name regwatch 2>&1 | ForEach-Object { "$_" })
[IO.File]::WriteAllLines("$st/build.log", $build)
$hit = $build | Select-String -Pattern 'candidate: (.+)$' | Select-Object -Last 1
$candidate = if ($hit) { $hit.Matches.Groups[1].Value.Trim() } else { $null }
if (-not $candidate -or -not (Test-Path $candidate)) { $build | Select-Object -Last 40 | ForEach-Object { "BUILD $_" }; exit 3 }
$candidateCache = ($candidate -replace '/bin/single-flight/.*$', '')
$sharedTools = "$cacheRoot/spiral-bin/toolchains"
if (-not (Test-Path "$candidateCache/toolchains")) { New-Item -ItemType SymbolicLink -Path "$candidateCache/toolchains" -Target $sharedTools | Out-Null }
"=== arm B toolchains -> $((Get-Item "$candidateCache/toolchains").Target)"
$tables = @{}
foreach ($arm in @(@('A', ''), @('B', $candidateCache))) {
    if ($arm[1]) { $env:SPIRAL_BIN_CACHE_DIR = $arm[1] } else { Remove-Item Env:SPIRAL_BIN_CACHE_DIR -ErrorAction Ignore }
    Push-Location $c
    $started = Get-Date
    $out = @(& pwsh -NoProfile -NonInteractive -File scripts/test.ps1 -Suite all -Native 2>&1 | ForEach-Object { "$_" })
    Pop-Location
    [IO.File]::WriteAllLines("$st/suite-$($arm[0]).log", $out)
    $results = ($out | Select-String -Pattern '^results: (.+results\.tsv)$' | Select-Object -Last 1).Matches.Groups[1].Value
    "=== arm $($arm[0]) exit=$LASTEXITCODE minutes=$([int]((Get-Date) - $started).TotalMinutes) results=$results"
    if ($results -and (Test-Path $results)) { Copy-Item $results "$st/results-$($arm[0]).tsv" -Force; $tables[$arm[0]] = Import-Csv -Delimiter "`t" $results }
}
Remove-Item Env:SPIRAL_BIN_CACHE_DIR -ErrorAction Ignore
if (-not $tables.A -or -not $tables.B) { "=== COMPARE-SKIPPED missing results"; exit 4 }
$a = @{}; foreach ($r in $tables.A) { $a["$($r.id)|$($r.backend)"] = $r }
$rows = foreach ($r in $tables.B) {
    $k = "$($r.id)|$($r.backend)"; $o = $a[$k]
    if (-not $o) { [pscustomobject]@{ backend = $r.backend; id = $r.id; change = 'new'; detail = '' }; continue }
    $behaviour = @('compile', 'native', 'exit', 'stdout') | Where-Object { $o.$_ -ne $r.$_ } | ForEach-Object { "$_ $($o.$_) -> $($r.$_)" }
    if ($behaviour) { [pscustomobject]@{ backend = $r.backend; id = $r.id; change = 'behaviour'; detail = $behaviour -join '; ' } }
    elseif ($o.residual -ne $r.residual) { [pscustomobject]@{ backend = $r.backend; id = $r.id; change = 'codegen'; detail = '' } }
}
$rows | Export-Csv -Delimiter "`t" -NoTypeInformation "$st/changed.tsv"
"=== keyed compare: A rows $($tables.A.Count), B rows $($tables.B.Count), changed $(@($rows).Count)"
$ranA = @{}; $tables.A | Where-Object native -eq 'ran' | Group-Object backend | ForEach-Object { $ranA[$_.Name] = $_.Count }
$tables.B | Group-Object backend | Sort-Object Name | ForEach-Object {
    $b = $_.Name; $mine = @($rows | Where-Object { $_.backend -eq $b })
    $ranB = @($_.Group | Where-Object native -eq 'ran').Count
    $verdict = if ($ranB -ne [int]$ranA[$b]) { "NO-VERDICT ran A=$([int]$ranA[$b]) B=$ranB" } else { "ran $ranB" }
    "    {0,-10} rows {1,5}  codegen {2,4}  behaviour {3,4}  new {4,3}  {5}" -f $b, $_.Count, @($mine | Where-Object change -eq 'codegen').Count, @($mine | Where-Object change -eq 'behaviour').Count, @($mine | Where-Object change -eq 'new').Count, $verdict
}
"=== behaviour changes (first 15):"
$rows | Where-Object change -eq 'behaviour' | Select-Object -First 15 | ForEach-Object { "    $($_.backend) $($_.id): $($_.detail)" }
Remove-Item -Recurse -Force "$cacheRoot/spiral-bin-candidates/regwatch" -ErrorAction Ignore
"=== REGWATCH-DONE"
