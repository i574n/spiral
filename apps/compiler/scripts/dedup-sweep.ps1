param(
    [Parameter(Mandatory)] [string] $Root,
    [Parameter(Mandatory)] [string] $Out,
    [string] $Done = "$Out.done",
    [int] $MaxSeconds = 2100,
    [int] $PackageSeconds = 900,
    [string] $Dll = (Join-Path ($env:LOCALAPPDATA ?? (Join-Path $HOME '.cache')) 'spiral-bin/bin/single-flight/SpiralCompiler/Release/net11.0/SpiralCompiler.dll'),
    [string] $Dotnet = '',
    [string] $LibRoot = '',
    [string] $PackageDir = ''
)
$ErrorActionPreference = 'Continue'
if ($LibRoot) { $env:SPIRAL_LIB_ROOT = $LibRoot }
if (-not $PackageDir -and $LibRoot) { $derived = Join-Path (Split-Path $LibRoot) 'deps/The-Spiral-Language/VS Code Plugin'; if (Test-Path -LiteralPath $derived) { $PackageDir = $derived } }
if ($PackageDir) { $env:SPIRAL_COMPILER_PACKAGE_DIR = $PackageDir }
if (-not $Dotnet) {
    $cached = Join-Path (Split-Path (Split-Path (Split-Path (Split-Path (Split-Path (Split-Path $Dll)))))) 'toolchains/dotnet/dotnet'
    $Dotnet = if (Test-Path $cached) { $cached } elseif (Test-Path "$cached.exe") { "$cached.exe" } else { 'dotnet' }
}
$packages = @(Get-ChildItem -LiteralPath $Root -Directory | Where-Object { (Test-Path (Join-Path $_.FullName 'package.spiproj')) -or (Test-Path (Join-Path $_.FullName 'spiral.toml')) } | Sort-Object Name)
$finished = @{}
if (Test-Path -LiteralPath $Done) { Get-Content -LiteralPath $Done | Where-Object { $_ } | ForEach-Object { $finished[$_] = $true } }
$todo = @($packages | Where-Object { -not $finished.ContainsKey($_.Name) })
$core = (Get-Content -Raw (Join-Path (Split-Path $Dll) 'build-identity.json') | ConvertFrom-Json).sourceSha16
"dedup-sweep: core $core; packages $($packages.Count), already done $($finished.Count), left $($todo.Count); budget $MaxSeconds s"
$start = Get-Date; $rows = 0; $ran = 0; $failed = 0
foreach ($p in $todo) {
    if (((Get-Date) - $start).TotalSeconds -ge $MaxSeconds) { break }
    $proc = Start-Process -FilePath $Dotnet -ArgumentList @("`"$Dll`"", 'dedup', "`"$($p.FullName)`"") -NoNewWindow -PassThru -RedirectStandardOutput "$Out.package.out" -RedirectStandardError "$Out.package.err"
    $null = $proc.Handle
    if ($proc.WaitForExit($PackageSeconds * 1000)) { $code = $proc.ExitCode }
    else { try { $proc.Kill($true) } catch { }; $null = $proc.WaitForExit(30000); $code = 'timeout' }
    $o = @(Get-Content -LiteralPath "$Out.package.out", "$Out.package.err" -ErrorAction SilentlyContinue | ForEach-Object { "$_" })
    if ($code -eq 'timeout') { $o += "no result after $PackageSeconds s, process tree stopped" }
    $lines = @($o | Where-Object { $_ -match "^[0-9a-f]{16}`t" })
    if ($lines.Count) { Add-Content -LiteralPath $Out -Value $lines }
    if ("$code" -ne '0') { $failed++; "dedup-sweep: $($p.Name) exit $code | $(($o | Select-Object -Last 1))" }
    Add-Content -LiteralPath $Done -Value $p.Name
    $rows += $lines.Count; $ran++
}
$left = $todo.Count - $ran
"dedup-sweep: ran $ran packages in $([int]((Get-Date) - $start).TotalSeconds) s, rows $rows, failed $failed, left $left"
if ($left -eq 0) { 'DEDUP-SWEEP-COMPLETE' }
