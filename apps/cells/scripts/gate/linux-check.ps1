param([Parameter(Mandatory)] [string] $Stage, [string] $Base = 'addon1', [string] $Cells = "$Stage/cells3.tgz", [string] $Dotnet = $env:SPIRAL_DOTNET, [string] $Dll = $env:SPIRAL_COMPILER_DLL)
if (-not $Dotnet -or -not $Dll) { throw 'linux-check.ps1 / set SPIRAL_DOTNET and SPIRAL_COMPILER_DLL (or -Dotnet, -Dll)' }
$A = "$Stage/mb-$Base"; $W = "$Stage/mb-check"
Remove-Item -LiteralPath $W -Recurse -Force -ErrorAction SilentlyContinue
$beside = "$(tar -xzOf $Cells apps/cells/spi/package.spiproj 2>$null)" -match '\.\./\.\./\.\./\.\./spiral/lib'
$L = $beside ? "$W/spiral" : $W; $H = $beside ? "$W/rig" : $W
New-Item -ItemType Directory -Force "$L/apps", "$H/apps" | Out-Null
foreach ($n in 'lib', 'deps', 'rust-toolchain.toml') { ln -s "$A/$n" "$L/$n" }
tar -xzf $Cells -C $H 2>$null
"layout: $($beside ? 'rig beside spiral' : 'cells inside spiral')"
$env:SPIRAL_LIB = "$L/lib/spiral"; $env:SPIRAL_COMPILER_PACKAGE_DIR = "$L/deps/The-Spiral-Language/VS Code Plugin"
foreach ($d in 'spi/main.spi', 'addons/livebook/spi/livebook_main.spi') {
    Set-Location (Split-Path "$H/apps/cells/$d")
    $out = & $Dotnet $Dll --check (Split-Path $d -Leaf) 2>&1 | ForEach-Object { "$_" }
    "@@ $d rc=$LASTEXITCODE"
    $out | Where-Object { $_ -notmatch '^warning' } | Select-Object -First 40 | ForEach-Object { $_.Substring(0, [Math]::Min(400, $_.Length)) }
}
