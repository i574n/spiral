param([Parameter(Mandatory)] [string] $Stage, [Parameter(Mandatory)] [string] $Tag, [Parameter(Mandatory)] [int] $Part, [Parameter(Mandatory)] [string] $Match, [switch] $Last)
$ErrorActionPreference = 'Continue'
$S = $Stage; $A = "$S/mb-addon1"; $W = "$S/mb-$Tag"; $O = "$S/mb-$Tag-logs/part$Part"
$verdict = "VERDICT cells $Tag part ${Part}: VOID, the part did not finish"
$beside = "$(tar -xzOf "$S/cells-$Tag.tgz" apps/cells/spi/package.spiproj 2>$null)" -match '\.\./\.\./\.\./\.\./spiral/lib'
$L = $beside ? "$W/spiral" : $W; $H = $beside ? "$W/rig" : $W
try {
    New-Item -ItemType Directory -Force $O | Out-Null
    if (-not (Test-Path "$H/apps/cells/spi")) {
        New-Item -ItemType Directory -Force "$L/apps", "$H/apps" | Out-Null
        Get-ChildItem $A -Force | Where-Object Name -ne 'apps' | ForEach-Object { cp -a $_.FullName "$L/" }
        cp -a "$A/apps/compiler" "$L/apps/"
    }
    Remove-Item -LiteralPath "$H/apps/cells/spi" -Recurse -Force -ErrorAction SilentlyContinue
    tar -xzf "$S/cells-$Tag.tgz" -C $H 2>$null
    if (-not (Test-Path "$H/apps/cells/spi/main.spi")) { throw 'the package did not unpack' }
    "layout: $($beside ? 'rig beside spiral' : 'cells inside spiral')" | Out-Host
    $env:SPIRAL_LIB = "$L/lib/spiral"; $env:SPIRAL_CELLS_WARM = '0'; $env:SPIRAL_CELLS_MEMO = '0'; $env:SPIRAL_CELLS_GATE_WINDOW = '0'; $env:SPIRAL_CELLS_TIMEOUT_SCALE = '2'
    $env:SPIRAL_CELLS_OPTIONAL_TARGETS = 'cuda,wgsl,lua,wasm,lean'; $env:DOTNET_NOLOGO = '1'
    $env:SPIRAL_COMPILER_PACKAGE_DIR = "$L/deps/The-Spiral-Language/VS Code Plugin"; $env:PATH = "/usr/local/bin:$HOME/.cargo/bin:$env:PATH"
    Set-Location "$H/apps/cells"
    pwsh -NoProfile -File spi/cells.ps1 build *> "$O/build.log"; $rc = $LASTEXITCODE
    "@@ build rc=$rc"
    if ($rc) { Select-String "$O/build.log" -Pattern 'rror:|ETY-' | Select-Object -First 8 | ForEach-Object { $_.Line }; throw 'Cells did not build' }
    $addon = ''
    if ($Part -eq 1) {
        $bad = foreach ($n in 'smart_cell', 'livebook_sim', 'cell_output', 'livebook_wire') {
            pwsh -NoProfile -File spi/run_notebook.ps1 --gate --path "$H/apps/cells/addons/livebook/spi/$n.spi" *> "$O/addon-$n.log"; "@@ addon $n rc=$LASTEXITCODE" | Out-Host; if ($LASTEXITCODE) { $n } }
        $addon = $bad ? "; addon failed: $($bad -join ' ')" : '; addon 4 of 4'
    }
    pwsh -NoProfile -File spi/ci_check.ps1 -Out "$O/core" -Roots apps/cells/spi -Match $Match -PathsPerRun 3 *> "$O/core.log"
    $rows = @(Import-Csv "$O/core/cells-gate.tsv" -Delimiter "`t")
    $run = ($rows | Measure-Object executed -Sum).Sum; $failed = ($rows | Measure-Object failed -Sum).Sum
    $red = $rows | Where-Object { [int]$_.failed } | ForEach-Object { "$(Split-Path $_.file -Leaf): $($_.failed_targets)" }
    $red | ForEach-Object { "RED $_" }
    $state = if (-not $run -or -not $rows.Count) { 'VOID' } elseif ($failed -or $addon -match 'failed') { 'FAIL' } else { 'PASS' }
    $verdict = "VERDICT cells $Tag part ${Part}: $state, $($run - $failed) of $run tests in $($rows.Count) files$addon; logs $O"
} catch { $verdict = "VERDICT cells $Tag part ${Part}: VOID, $_" }
finally {
    Set-Location /
    Get-ChildItem "$O/core" -Directory -Filter 'metrics-*' -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    Get-ChildItem $O -Recurse -File -Filter *.log -ErrorAction SilentlyContinue | Where-Object Length -gt 8MB | ForEach-Object { $x = Get-Content $_.FullName -Tail 20000; $x | Set-Content $_.FullName }
    if ($Last) { Remove-Item -LiteralPath $W, "$S/cells-$Tag.tgz" -Recurse -Force -ErrorAction SilentlyContinue }
    $verdict
}
exit ($verdict -match ': PASS' ? 0 : 1)
