param([Parameter(Mandatory)] [string] $Stage, [Parameter(Mandatory)] [string] $Tag, [string] $Base = 'addon1', [string] $Roots = 'lib/spiral,apps/transformer,apps/compiler/samples/mega_spiral_proves_spiral_relative_consistency,apps/compiler/samples/mega_omniledger_erp_kernel,apps/compiler/samples/gadt_nat_stress,apps/compiler/samples/mega_brzozowski_derivatives', [string] $Optional = 'cuda,wgsl,lua')
$ErrorActionPreference = 'Continue'
$S = $Stage; $A = "$S/mb-$Base"; $W = "$S/ci-$Tag"; $O = "$S/ci-$Tag-out"
$verdict = "VERDICT cells-ci ${Tag}: VOID, the job did not finish"
$beside = "$(tar -xzOf "$S/cells-ci-$Tag.tgz" apps/cells/spi/package.spiproj 2>$null)" -match '\.\./\.\./\.\./\.\./spiral/lib'
$L = "$W/spiral"; $H = $beside ? "$W/rig" : $L
try {
    Remove-Item -LiteralPath $W, $O -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force "$L/apps", "$H/apps", $O | Out-Null
    cp -a "$A/deps" "$A/rust-toolchain.toml" "$L/"
    cp -a "$A/apps/compiler" "$L/apps/"
    Remove-Item -LiteralPath "$L/apps/compiler/samples" -Recurse -Force -ErrorAction SilentlyContinue
    tar -xzf "$S/ci-$Tag.tgz" -C $L
    tar -xzf "$S/cells-ci-$Tag.tgz" -C $H
    if (-not (Test-Path "$H/apps/cells/spi/main.spi") -or -not (Test-Path "$L/lib/spiral")) { throw 'the working tree did not unpack' }
    "layout: $($beside ? 'rig beside spiral' : 'cells inside spiral')"
    $env:SPIRAL_LIB = "$L/lib/spiral"; $env:SPIRAL_CELLS_WARM = '0'; $env:SPIRAL_CELLS_MEMO = '0'; $env:SPIRAL_CELLS_GATE_WINDOW = '0'
    $env:SPIRAL_CELLS_OPTIONAL_TARGETS = $Optional; $env:DOTNET_NOLOGO = '1'
    $env:SPIRAL_COMPILER_PACKAGE_DIR = "$L/deps/The-Spiral-Language/VS Code Plugin"; $env:PATH = "/usr/local/bin:$HOME/.cargo/bin:$env:PATH"
    Set-Location "$H/apps/cells"
    pwsh -NoProfile -File spi/cells.ps1 build *> "$O/build.log"; $rc = $LASTEXITCODE
    "@@ cells build rc=$rc"
    if ($rc) { Select-String "$O/build.log" -Pattern '^error|ETY-' | Select-Object -First 8 | ForEach-Object { $_.Line }; throw 'Cells did not build' }
    Set-Location $L
    $at = Get-Date
    pwsh -NoProfile -File "$H/apps/cells/spi/ci_check.ps1" -Out "$O/cells-gate" -Roots $Roots *> "$O/ci_check.log"; $crc = $LASTEXITCODE
    "@@ ci_check rc=$crc secs=$([int]((Get-Date) - $at).TotalSeconds)"
    Select-String "$O/ci_check.log" -Pattern '^cells gate|^gleam dial' | ForEach-Object { $_.Line.Substring(0, [Math]::Min(400, $_.Line.Length)) }
    $tsv = "$O/cells-gate/cells-gate.tsv"
    if (-not (Test-Path $tsv)) { throw 'no cells-gate.tsv produced' }
    $lines = @(Get-Content $tsv | Where-Object { $_ -ne '' }); $header = $lines[0] -split "`t"
    $md = [Collections.Generic.List[string]]::new(); $md.Add('## Cells gate metrics'); $md.Add('')
    $md.Add('| ' + ($header -join ' | ') + ' |'); $md.Add('| ' + (($header | ForEach-Object { '---' }) -join ' | ') + ' |')
    foreach ($row in $lines | Select-Object -Skip 1) { $md.Add('| ' + (($row -split "`t") -join ' | ') + ' |') }
    $metrics = @(Get-ChildItem "$O/cells-gate" -Filter 'metrics-*' -Directory -ErrorAction SilentlyContinue)
    if ($metrics) { $md.Add(''); $md.Add("metrics folders: $($metrics.Count) (per-test timings in metrics-*/tests.tsv)") }
    [IO.File]::WriteAllText("$O/summary.md", ($md -join "`n") + "`n")
    $rows = @(Import-Csv $tsv -Delimiter "`t"); $run = ($rows | Measure-Object executed -Sum).Sum; $failed = ($rows | Measure-Object failed -Sum).Sum
    $rows | Where-Object { [int]$_.failed } | ForEach-Object { "RED $(Split-Path $_.file -Leaf): $($_.failed_targets)" }
    Push-Location $O; tar -czf "$S/ci-$Tag-out.tgz" summary.md cells-gate/cells-gate.tsv cells-gate/gleam-dial.tsv ci_check.log; Pop-Location
    $state = if (-not $run -or $rows.Count -lt 2) { 'VOID' } elseif ($failed) { 'RED' } else { 'PASS' }
    $verdict = "VERDICT cells-ci ${Tag}: $state, $($rows.Count) files reported, $($run - $failed) of $run tests passed, markdown table $($md.Count) lines in summary.md, $($metrics.Count) metrics folders; kept $S/ci-$Tag-out.tgz"
} catch { $verdict = "VERDICT cells-ci ${Tag}: VOID, $_" }
finally {
    Set-Location /
    Remove-Item -LiteralPath $W, "$S/ci-$Tag.tgz", "$S/cells-ci-$Tag.tgz" -Recurse -Force -ErrorAction SilentlyContinue
    $verdict
}
exit ($verdict -match ': PASS' ? 0 : 1)