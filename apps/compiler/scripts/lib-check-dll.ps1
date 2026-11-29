param(
    [Parameter(Mandatory)] [string] $Dll,
    [Parameter(Mandatory)] [string[]] $Files,
    [Parameter(Mandatory)] [string] $Out,
    [string] $Detail = '',
    [string] $Tag = 'dll'
)
$ErrorActionPreference = 'Stop'
if (-not (Test-Path $Dll)) { throw "no compiler at $Dll" }
$Files = @($Files | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
$env:SPIRAL_COMPILER_DLL = $Dll
$build = Join-Path $env:LOCALAPPDATA "spiral-bin/mix-builds/lib-gate-$Tag"
$checker = (Resolve-Path (Join-Path $PSScriptRoot '..\..\cells\spi\lib_check.ps1')).Path
"lib-check-dll $(Get-Date -Format 'HH:mm') dll=$Dll core=$((Get-FileHash (Join-Path (Split-Path $Dll) 'SpiralCompilerCore.dll')).Hash.Substring(0, 16)) files=$($Files.Count) build=$build" | Set-Content $Out
foreach ($f in $Files) {
    $t0 = Get-Date
    $checkArgs = @('-NoProfile', '-File', $checker, '-File', $f, '-Compiler', 'process', '-BuildPath', $build)
    if ($Detail) { $checkArgs += @('-Detail', $Detail) }
    $lines = @(pwsh @checkArgs 2>&1 | ForEach-Object { "$_" })
    $code = $LASTEXITCODE
    $summary = @($lines | Where-Object { $_ -match '^tests: |^type errors: |^failed: |^lib-gate /' }) -join ' | '
    "$f exit=$code wall=$([int]((Get-Date) - $t0).TotalSeconds)s $summary" | Add-Content $Out
    if ($f -eq $Files[0] -and $summary -match 'lib-gate /') { 'ABORT: the first file ran nothing (smoke failed)' | Add-Content $Out; exit 2 }
    if ($Detail) { $lines | Where-Object { $_ -match [regex]::Escape($Detail) -or $_ -match 'Error trace on line' } | Select-Object -First 12 | ForEach-Object { "    $_" } | Add-Content $Out }
}
'done' | Add-Content $Out
