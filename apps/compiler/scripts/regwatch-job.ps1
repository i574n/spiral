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
. "$c/scripts/env.ps1"
. "$c/scripts/corpus.ps1"
Set-StrictMode -Off
$env:SPIRAL_WORKSPACE_ROOT = $c
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
$dotnet = Resolve-SpiralDotnet
$arms = [ordered]@{ A = Get-SpiralCompilerDll 'single-flight'; B = $(if (Test-Path $candidate -PathType Container) { "$candidate/SpiralCompiler.dll" } else { $candidate }) }
$families = @(New-FamilyPrograms $c "$st/families")
$same = 0; $refused = 0; $changed = @()
foreach ($f in $families) {
    foreach ($backend in 'Rust', 'C', 'Zig', 'Gleam', 'TypeScript', 'Python', 'Lua', 'Wasm') {
        $hash = @{}
        foreach ($arm in $arms.Keys) {
            $file = "$($f.Directory)/$arm-$backend.txt"
            Push-Location $f.Directory
            $null = & $dotnet $arms[$arm] --backend $backend main.spi $file 2>&1
            Pop-Location
            $hash[$arm] = if (Test-Path $file) { (Get-FileHash $file).Hash } else { 'refused' }
        }
        if ($hash.A -ne $hash.B) { $changed += "$(Split-Path $f.Directory -Leaf)/$backend" } elseif ($hash.A -eq 'refused') { $refused++ } else { $same++ }
    }
}
"=== test families: $($families.Count) programs with $(($families.Cases | Measure-Object -Sum).Sum) cases; generated code identical $same, refused by both $refused, changed $($changed.Count) $(($changed | Select-Object -First 12) -join ' ')"
$mem = @(& pwsh -NoProfile -NonInteractive -File "$c/scripts/memory-check.ps1" -Dll $arms.B -Arms plain -MaxRssMbPerCompile 2.0 -OutDir "$st/memory" 2>&1 | ForEach-Object { "$_" })
$memCode = $LASTEXITCODE
[IO.File]::WriteAllLines("$st/memory.log", $mem)
"=== memory-check arm B exit $memCode $((($mem | Select-String -Pattern 'VERDICT' | Select-Object -Last 1).Line))"
Remove-Item -Recurse -Force "$cacheRoot/spiral-bin-candidates/regwatch" -ErrorAction Ignore
"=== REGWATCH-DONE"
