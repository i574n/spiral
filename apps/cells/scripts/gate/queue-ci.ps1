param([Parameter(Mandatory)] [string] $Tag, [string] $On = $env:CELLS_GATE_NODE, [string] $Stage = $env:CELLS_GATE_STAGE, [string] $As = 'microblog', [string] $Rig = $env:RIG_EXE, [int] $TimeoutMs = 21600000)
$ErrorActionPreference = 'Stop'
if (-not $On -or -not $Stage) { throw 'queue-ci.ps1 / set -On and -Stage (or CELLS_GATE_NODE, CELLS_GATE_STAGE)' }
$rig = if ($Rig) { $Rig } elseif ($found = Get-Command rig -CommandType Application -ErrorAction Ignore | Select-Object -First 1) { $found.Source } else { Join-Path $env:LOCALAPPDATA 'kit/bin/rig.exe' }
$cellsRepo = (Resolve-Path "$PSScriptRoot/../../../..").Path
$spiral = (& { . (Join-Path $PSScriptRoot '../../spi/spiral_root.ps1'); Get-SpiralRoot })
$scratch = Join-Path ([IO.Path]::GetTempPath()) 'cells-gate'; New-Item -ItemType Directory -Force $scratch | Out-Null
$out = Join-Path $scratch "ci-$Tag.tgz"; $cellsOut = Join-Path $scratch "cells-ci-$Tag.tgz"
$skip = '.elixir', '.mix', '.hex', 'build', 'node_modules', 'deps', '_build', 'target' | ForEach-Object { "--exclude=$_" }
$paths = 'lib', 'README.md', 'workspace', 'apps/transformer', 'apps/compiler/samples/mega_spiral_proves_spiral_relative_consistency', 'apps/compiler/samples/mega_omniledger_erp_kernel', 'apps/compiler/samples/gadt_nat_stress', 'apps/compiler/samples/mega_brzozowski_derivatives'
Push-Location $spiral; & tar -czf $out @skip @paths; $rc = $LASTEXITCODE; Pop-Location
if ($rc) { throw "queue-ci.ps1 / tar failed: $rc" }
Push-Location $cellsRepo; & tar -czf $cellsOut @skip apps/cells; $rc = $LASTEXITCODE; Pop-Location
if ($rc) { throw "queue-ci.ps1 / Cells tar failed: $rc" }
scp -q $out "${On}:$Stage/ci-$Tag.tgz"; if ($LASTEXITCODE) { throw 'queue-ci.ps1 / package upload failed' }
scp -q $cellsOut "${On}:$Stage/cells-ci-$Tag.tgz"; if ($LASTEXITCODE) { throw 'queue-ci.ps1 / Cells upload failed' }
scp -q "$PSScriptRoot/linux-ci.ps1" "${On}:$Stage/cells-linux-ci.ps1"; if ($LASTEXITCODE) { throw 'queue-ci.ps1 / runner upload failed' }
"queue-ci.ps1 / $([int]((Get-Item $out).Length / 1KB)) KB; $(& $rig job start --on $On --as $As "$As-$Tag" $TimeoutMs pwsh -NoProfile -File "$Stage/cells-linux-ci.ps1" -Stage $Stage -Tag $Tag 2>&1 | Select-Object -Last 1)"