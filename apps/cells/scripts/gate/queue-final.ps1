param([string] $Label = 'final', [string] $On = $env:CELLS_GATE_NODE, [string] $Stage = $env:CELLS_GATE_STAGE, [string] $As = 'microblog', [string] $Rig = $env:RIG_EXE, [string] $Dotnet = $env:CELLS_GATE_DOTNET, [string] $Dll = $env:CELLS_GATE_COMPILER_DLL)
$ErrorActionPreference = 'Stop'
if (-not $On -or -not $Stage -or -not $Dotnet -or -not $Dll) { throw 'queue-final.ps1 / set -On -Stage -Dotnet -Dll (or CELLS_GATE_NODE, CELLS_GATE_STAGE, CELLS_GATE_DOTNET, CELLS_GATE_COMPILER_DLL)' }
$rig = if ($Rig) { $Rig } elseif ($found = Get-Command rig -CommandType Application -ErrorAction Ignore | Select-Object -First 1) { $found.Source } else { Join-Path $env:LOCALAPPDATA 'kit/bin/rig.exe' }
foreach ($runner in 'linux-check.ps1', 'linux-final.ps1') { scp -q "$PSScriptRoot/$runner" "${On}:$Stage/cells-$runner"; if ($LASTEXITCODE) { throw "queue-final.ps1 / could not upload $runner" } }
& "$PSScriptRoot/cells-up.ps1" -On $On -Remote "$Stage/cells3.tgz"
$check = @(ssh -o BatchMode=yes $On "pwsh -NoProfile -File $Stage/cells-linux-check.ps1 -Stage $Stage -Dotnet $Dotnet -Dll $Dll" | Select-String '@@|ETY' | ForEach-Object { $_.Line })
$check | Select-Object -First 6
if (@($check | Where-Object { $_ -match '^@@' -and $_ -notmatch 'rc=0' }).Count -or @($check | Where-Object { $_ -match '^@@' }).Count -lt 2) { 'type check failed: nothing queued'; exit 1 }
& "$PSScriptRoot/cells-up.ps1" -On $On -Remote "$Stage/cells-$Label.tgz"
ssh -o BatchMode=yes $On "rm -rf $Stage/mb-$Label"
$parts = @('^[a-c]', '^[d-l]', '^[mn]', '^[o-s]', '^[t-z]'); $prev = $null
for ($i = 1; $i -le 5; $i++) {
    $a = @('job', 'start', '--on', $On, '--as', $As); if ($prev) { $a += '--after', $prev }
    $a += "$As-$Label-linux$i", '9000000', 'pwsh', '-NoProfile', '-File', "$Stage/cells-linux-final.ps1", '-Stage', $Stage, '-Tag', $Label, '-Part', "$i", '-Match', $parts[$i - 1]
    if ($i -eq 5) { $a += '-Last' }
    $s = "$(& $rig @a 2>&1 | Select-Object -Last 1)"; $id = [regex]::Match($s, 'id=(job-\S+)').Groups[1].Value
    "$i $id $(if (-not $id) { $s })"; if (-not $id) { break }; $prev = $id
}