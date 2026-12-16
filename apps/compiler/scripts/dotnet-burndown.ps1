#requires -Version 7
param(
    [string] $Backlog = $env:RIG_BACKLOG_ROOT,
    [string] $Goal = 'SELF-HOSTED-DOTNET-FREE',
    [string[]] $Require = @('SELF-HOSTED-INFER', 'SELF-HOSTED-PREPASS', 'SELF-HOSTED-PARTEVAL', 'SELF-HOSTED-ENGINE', 'SELF-HOSTED-RUST', 'SELF-HOSTED-GLEAM', 'SELF-HOSTED-S3-WASM', 'SELF-HOSTED-DRIVER-S3-CLI'),
    [int] $FlatDays = 7,
    [string] $Kit = 'kit',
    [string] $As = 'compiler',
    [switch] $Record,
    [string] $PlantedRows = '',
    [string] $AlertTool = '',
    [string] $AlertNode = 'workstation'
)
$ErrorActionPreference = 'Stop'
if (-not $Backlog) { throw 'pass -Backlog <backlog root> or set RIG_BACKLOG_ROOT' }
if ($PlantedRows -and $Record) { throw '-PlantedRows reads planted rows for a test and never records; drop -Record' }
$Require = @($Require | ForEach-Object { $_ -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ })

$tasks = @((& $Kit agile list $Backlog all --json | ConvertFrom-Json).tasks)
if (-not $tasks.Count) { throw "no items read from $Backlog" }
$byId = @{}; foreach ($t in $tasks) { $byId[$t.id] = $t }
if (-not $byId.ContainsKey($Goal)) { throw "goal $Goal is not in the backlog" }

$children = @{}
foreach ($line in [IO.File]::ReadLines((Join-Path $Backlog 'state/parents.spi'))) {
    $m = [regex]::Match($line, 'Parent \("([^"]+)", "([^"]+)"\)')
    if ($m.Success) { $children[$m.Groups[2].Value] = @($children[$m.Groups[2].Value]) + $m.Groups[1].Value | Where-Object { $_ } }
}

function Get-Deps([string] $id) {
    $named = @(($byId[$id].deps -split ',') | ForEach-Object { $_.Trim() })
    $waited = @(@($byId[$id].waits) | Where-Object { $_ -and $_.kind -eq 'item' } | ForEach-Object { "$($_.value)".Trim() })
    @($named + $waited | Where-Object { $_ -and $byId.ContainsKey($_) } | Select-Object -Unique)
}
function Test-Open([string] $id) { $byId[$id].status -notin 'Done', 'Dropped' }
function Get-Remaining([string] $id) { if (Test-Open $id) { [double]$byId[$id].estimate_minutes * (100 - [double]$byId[$id].progress) / 6000 } else { 0.0 } }

function Get-Closure([string] $root, [bool] $withChildren) {
    $seen = [Collections.Generic.HashSet[string]]::new(); $queue = [Collections.Generic.Queue[string]]::new(); $queue.Enqueue($root)
    while ($queue.Count) {
        $id = $queue.Dequeue(); if (-not $seen.Add($id)) { continue }
        foreach ($d in Get-Deps $id) { $queue.Enqueue($d) }
        if ($withChildren) { foreach ($c in @($children[$id])) { if ($c -and $byId.ContainsKey($c)) { $queue.Enqueue($c) } } }
    }
    $seen
}

$memo = @{}
function Get-CriticalPath([string] $id, [Collections.Generic.HashSet[string]] $onPath) {
    if ($memo.ContainsKey($id)) { return $memo[$id] }
    if (-not $onPath.Add($id)) { return @{ Hours = 0.0; Path = @() } }
    $best = @{ Hours = 0.0; Path = @() }
    foreach ($d in Get-Deps $id) { if (Test-Open $d) { $r = Get-CriticalPath $d $onPath; if ($r.Hours -gt $best.Hours) { $best = $r } } }
    [void]$onPath.Remove($id)
    $result = @{ Hours = (Get-Remaining $id) + $best.Hours; Path = @($id) + $best.Path }
    $memo[$id] = $result; $result
}

$depsOnly = Get-Closure $Goal $false
$withChildren = Get-Closure $Goal $true
$openDeps = @($depsOnly | Where-Object { Test-Open $_ })
$openAll = @($withChildren | Where-Object { Test-Open $_ })
$hoursDeps = ($openDeps | ForEach-Object { Get-Remaining $_ } | Measure-Object -Sum).Sum
$hoursAll = ($openAll | ForEach-Object { Get-Remaining $_ } | Measure-Object -Sum).Sum
$cp = Get-CriticalPath $Goal ([Collections.Generic.HashSet[string]]::new())
$today = (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd')

'{0} {1}: deps closure {2} items ({3} open, {4:N1} h); with children {5} items ({6} open, {7:N1} h)' -f $today, $Goal, $depsOnly.Count, $openDeps.Count, $hoursDeps, $withChildren.Count, $openAll.Count, $hoursAll
'critical path {0:N1} h: {1}' -f $cp.Hours, (($cp.Path | ForEach-Object { '{0} ({1:N0} h)' -f $_, (Get-Remaining $_) }) -join ' -> ')

$missing = @($Require | Where-Object { -not $depsOnly.Contains($_) })
$onlyByParent = @($withChildren | Where-Object { -not $depsOnly.Contains($_) -and (Test-Open $_) })
foreach ($r in $Require) { '  stage {0,-24} {1}' -f $r, $(if ($depsOnly.Contains($r)) { "in the deps closure ($($byId[$r].status), $($byId[$r].progress)%)" } elseif ($withChildren.Contains($r)) { 'reached only through parent links' } elseif ($byId.ContainsKey($r)) { 'NOT REACHED' } else { 'NOT IN THE BACKLOG' }) }
if ($onlyByParent.Count) { '  open items reached only through parent links: {0}' -f (($onlyByParent | Sort-Object) -join ', ') }

$history = foreach ($line in [IO.File]::ReadLines($(if ($PlantedRows) { $PlantedRows } else { Join-Path $Backlog 'state/agile.spi' }))) {
    $m = [regex]::Match($line, ('^inl note_of_\w+ \(\) = Note \("{0}", \d+u32, "(\d{{4}}-\d\d-\d\d)T[^"]*", "[^"]*", "burndown: cp=([\d.]+)h' -f [regex]::Escape($Goal)))
    if ($m.Success) { [pscustomobject]@{ Day = $m.Groups[1].Value; Cp = [double]$m.Groups[2].Value } }
}
$history = @($history | Sort-Object Day)
$cutoff = (Get-Date).ToUniversalTime().AddDays(-$FlatDays).ToString('yyyy-MM-dd')
$old = @($history | Where-Object { $_.Day -le $cutoff } | Select-Object -Last 1)
$flat = $old.Count -and $cp.Hours -ge $old[0].Cp
if ($old.Count) { 'critical path {0} days ago ({1}): {2:N1} h; now {3:N1} h' -f $FlatDays, $old[0].Day, $old[0].Cp, $cp.Hours } else { "no recorded row $FlatDays or more days old yet ($($history.Count) rows recorded)" }

if ($Record -and -not ($history | Where-Object Day -eq $today)) {
    $text = 'burndown: cp={0:N1}h open={1:N1}h deps={2} items, with children {3:N1}h; critical path {4}; missing stages: {5}' -f $cp.Hours, $hoursDeps, $openDeps.Count, $hoursAll, ($cp.Path -join ' -> '), $(if ($missing.Count) { $missing -join ',' } else { 'none' })
    & $Kit agile note $Backlog $Goal $text --as $As | Select-Object -Last 1
}

function Send-Alert([string] $verdict) {
    if ($AlertTool) { & $AlertTool -Node $AlertNode -Lane $As -Minutes 0 -Status 'dotnet-burndown' -Since $today -Text $verdict }
}

if ($missing.Count) { $v = "VERDICT dotnet-burndown: RED (definition gap: $($missing -join ', ') not in the deps closure of $Goal)"; $v; Send-Alert $v; exit 1 }
if ($flat) { $v = "VERDICT dotnet-burndown: ALARM (critical path did not fall in $FlatDays days: $($old[0].Cp) h on $($old[0].Day), $([Math]::Round($cp.Hours, 1)) h now)"; $v; Send-Alert $v; exit 2 }
'VERDICT dotnet-burndown: GREEN (every required stage in the deps closure; critical path {0:N1} h)' -f $cp.Hours
