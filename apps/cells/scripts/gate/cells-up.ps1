param([string] $On = $env:CELLS_GATE_NODE, [Parameter(Mandatory)] [string] $Remote)
$ErrorActionPreference = 'Stop'
if (-not $On) { throw 'cells-up.ps1 / name the node with -On or CELLS_GATE_NODE' }
$spiral = (Resolve-Path "$PSScriptRoot/../../../..").Path
$scratch = Join-Path ([IO.Path]::GetTempPath()) 'cells-gate'; New-Item -ItemType Directory -Force $scratch | Out-Null
$out = Join-Path $scratch 'cells.tgz'
$skip = '.elixir', '.mix', '.hex', 'build', 'node_modules', 'deps', '_build', 'target' | ForEach-Object { "--exclude=$_" }
Push-Location $spiral
& tar -czf $out @skip apps/cells
Pop-Location
if ($LASTEXITCODE) { throw "cells-up.ps1 / tar failed: $LASTEXITCODE" }
scp -q $out "${On}:$Remote"
if ($LASTEXITCODE) { throw "cells-up.ps1 / scp failed: $LASTEXITCODE" }
"cells-up.ps1 / $([int]((Get-Item $out).Length / 1KB)) KB to ${On}:$Remote"