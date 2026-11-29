param(
    [Parameter(Mandatory)] [string] $Name,
    [string[]] $CoreAppliers = @(),
    [string[]] $HostAppliers = @(),
    [string[]] $Programs = @(),
    [int] $MaxWaitMin = 300,
    [string] $AvoidJobPattern = 'train'
)
$ErrorActionPreference = 'Stop'
$kit = @(
    $env:RIG_BIN, $env:KIT_BIN,
    $(if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'rig/bin/rig.exe' }),
    (Join-Path $HOME 'rigbin/rig.exe'),
    (Get-Command rig -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Source),
    $(if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'kit/bin/kit.exe' }),
    (Get-Command kit -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Source)
) | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
if (-not $kit) { throw 'neither rig nor kit is installed' }
$install = Join-Path $PSScriptRoot 'install-pack.ps1'
$CoreAppliers = @($CoreAppliers | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
$HostAppliers = @($HostAppliers | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
$Programs = @($Programs | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
$installArgs = @('-Name', $Name, '-CoreAppliers', ($CoreAppliers -join ','), '-HostAppliers', ($HostAppliers -join ','), '-Programs', ($Programs -join ','))
$deadline = (Get-Date).AddMinutes($MaxWaitMin)
$selfJob = @($env:RIG_JOB_ID, $env:KIT_JOB_ID) | Where-Object { $_ } | Select-Object -First 1
while ($true) {
    $blocking = @(& $kit job list 40 2>&1 | Select-String 'state=running' | Where-Object { $_ -match "label=\S*$AvoidJobPattern" -and -not ($selfJob -and $_ -match "\bid=$([regex]::Escape($selfJob))(\s|$)") })
    if (-not $blocking.Count) {
        $dryLog = Join-Path ([IO.Path]::GetTempPath()) "$Name-install-dry.log"
        pwsh -NoProfile -File $install @installArgs *> $dryLog
        if ($LASTEXITCODE -eq 0) { break }
        $refusal = @(Get-Content $dryLog -ErrorAction Ignore | Where-Object { $_ -match '^\s*\|\s+\S' -or $_ -match 'refus|do not reproduce|in use|uses the installed' } | ForEach-Object { ($_ -replace '^\s*\|\s*', '').Trim() } | Where-Object { $_ -and $_ -notmatch '^~+$' } | Select-Object -Last 1)
    }
    if ((Get-Date) -gt $deadline) { "$(Get-Date -Format HH:mm) gave up after $MaxWaitMin min: $(if ($blocking.Count) { 'a train is running' } elseif ($refusal.Count) { "the dry run kept refusing: $($refusal[0])" } else { 'the installed compiler stayed in use' })"; exit 3 }
    Start-Sleep 120
}
"$(Get-Date -Format HH:mm) clear: no running $AvoidJobPattern job and the dry run passes"
$waitMin = [Math]::Max(1, [int][Math]::Ceiling(($deadline - (Get-Date)).TotalMinutes))
"$(Get-Date -Format HH:mm) queued for the compiler-install window, waiting up to $waitMin min in place"
$win = & $kit window request compiler-install 180 --label "compiler install $Name" --wait $waitMin 2>&1 | Select-Object -Last 1
"$win"
if ("$win" -notmatch 'request ok id=') {
    if ("$win" -match 'id=(\S+)') { & $kit window release $Matches[1] 2>&1 | Out-Null }
    "$(Get-Date -Format HH:mm) gave up after $MaxWaitMin min: the compiler-install window was never granted ($win)"
    exit 3
}
$winId = if ("$win" -match 'id=(\S+)') { $Matches[1] }
$rc = 1
try {
    while ($true) {
        $out = @(pwsh -NoProfile -File $install @installArgs -Apply 2>&1 | ForEach-Object { "$_" })
        $rc = $LASTEXITCODE
        $out | Select-Object -Last 15
        "install exit=$rc"
        $holders = @($out | Where-Object { $_ -match 'IN USE pid=' } | ForEach-Object { $_.Trim() })
        if ($rc -eq 0 -or -not $holders.Count) { break }
        if ((Get-Date) -gt $deadline) { "$(Get-Date -Format HH:mm) gave up after $MaxWaitMin min: the installed compiler was still in use at apply time ($($holders -join '; '))"; break }
        "$(Get-Date -Format HH:mm) keeping the compiler-install window while the running holders drain: $($holders -join '; ')"
        Start-Sleep 60
    }
} finally { if ($winId) { & $kit window release $winId 2>&1 | Select-Object -Last 1 } }
exit $rc
