param([Parameter(Mandatory)] [string] $Tag, [Parameter(Mandatory)] [string] $Match, [string] $On = $env:CELLS_GATE_NODE, [string] $Stage = $env:CELLS_GATE_STAGE, [string] $As = 'microblog', [string] $Before, [string] $Rig = $env:RIG_EXE, [string] $Dotnet = $env:CELLS_GATE_DOTNET, [string] $Dll = $env:CELLS_GATE_COMPILER_DLL, [int] $Part = 2)
$ErrorActionPreference = 'Stop'
if (-not $On -or -not $Stage -or -not $Dotnet -or -not $Dll) { throw 'queue-gate.ps1 / set -On -Stage -Dotnet -Dll (or CELLS_GATE_NODE, CELLS_GATE_STAGE, CELLS_GATE_DOTNET, CELLS_GATE_COMPILER_DLL)' }
$rig = if ($Rig) { $Rig } elseif ($found = Get-Command rig -CommandType Application -ErrorAction Ignore | Select-Object -First 1) { $found.Source } else { Join-Path $env:LOCALAPPDATA 'kit/bin/rig.exe' }
if (-not (Test-Path $rig)) { throw "queue-gate.ps1 / rig not found at ${rig}: set -Rig or RIG_EXE" }
$spi = (Resolve-Path "$PSScriptRoot/../../spi").Path
& "$PSScriptRoot/cells-format.ps1" -On $On -Stage $Stage
foreach ($runner in 'linux-check.ps1', 'linux-final.ps1') { scp -q "$PSScriptRoot/$runner" "${On}:$Stage/cells-$runner"; if ($LASTEXITCODE) { throw "queue-gate.ps1 / could not upload $runner" } }
& "$PSScriptRoot/cells-up.ps1" -On $On -Remote "$Stage/cells3.tgz"
$check = @(ssh -o BatchMode=yes $On "pwsh -NoProfile -File $Stage/cells-linux-check.ps1 -Stage $Stage -Dotnet $Dotnet -Dll $Dll" | Select-String '@@|ETY' | ForEach-Object { $_.Line })
$check | Select-Object -First 6
if ($Before) { & "$PSScriptRoot/dangling.ps1" -Before $Before -Now $spi }
if (@($check | Where-Object { $_ -match '^@@' -and $_ -notmatch 'rc=0' }).Count -or @($check | Where-Object { $_ -match '^@@' }).Count -lt 2) { 'type check failed: nothing queued'; exit 1 }
& "$PSScriptRoot/cells-up.ps1" -On $On -Remote "$Stage/cells-$Tag.tgz"
"$(& $rig job start --on $On --as $As "$As-$Tag" 3600000 pwsh -NoProfile -File "$Stage/cells-linux-final.ps1" -Stage $Stage -Tag $Tag -Part $Part -Match $Match -Last 2>&1 | Select-Object -Last 1)"