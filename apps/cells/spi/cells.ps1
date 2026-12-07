$ErrorActionPreference = 'Stop'
$task, $taskArgs = $args
$homeDir = if ($env:USERPROFILE) { $env:USERPROFILE } else { $env:HOME }
$erlang = Join-Path $homeDir "scoop/apps/erlang/current/bin"
if (-not (Test-Path $erlang) -and $env:ERLANG_HOME) { $erlang = Join-Path $env:ERLANG_HOME "bin" }
$sep = [IO.Path]::PathSeparator
if (Test-Path $erlang) { $env:PATH = "$erlang$sep$env:PATH" }
$crashDumps = Join-Path ($env:LOCALAPPDATA ?? $homeDir) "spiral-bin/crash-dumps"
New-Item -ItemType Directory -Force $crashDumps | Out-Null
$env:ERL_CRASH_DUMP = Join-Path $crashDumps "erl_crash-$(Get-Date -Format yyyyMMdd-HHmmss)-$PID.dump"
if ($IsWindows) {
    . (Join-Path $PSScriptRoot "erl_memory_limit.ps1")
    $erlMemoryLimit = Start-ErlMemoryLimit
}
function Resolve-RealPath([string] $Path) {
    $full = [IO.Path]::GetFullPath($Path)
    $current = [IO.Path]::GetPathRoot($full)
    foreach ($part in $full.Substring($current.Length).Split([char[]] @('\', '/'), [StringSplitOptions]::RemoveEmptyEntries)) {
        $current = Join-Path $current $part
        $target = (Get-Item -LiteralPath $current -Force -ErrorAction Ignore).LinkTarget
        if ($target) { $current = Resolve-RealPath ([IO.Path]::GetFullPath($target, (Split-Path $current))) }
    }
    $current
}
Push-Location (Resolve-RealPath (Join-Path $PSScriptRoot ".."))

$bundleScripts = Join-Path (& { . (Join-Path $PSScriptRoot 'spiral_root.ps1'); Get-SpiralRoot }) "apps/compiler/scripts"
$dotnetRoot = $env:DOTNET_ROOT
$toolchain = & {
    . (Join-Path $bundleScripts "env.ps1")
    $dotnet = try { Resolve-SpiralDotnet } catch { $null }
    if (-not $dotnet) {
        Write-Host "cells.ps1 / no .NET 11 SDK: scripts/install-dotnet.ps1"
        & (Join-Path $bundleScripts "install-dotnet.ps1") | Out-Host
        $dotnet = Resolve-SpiralDotnet
    }
    if ($env:SPIRAL_COMPILER_DLL -and -not (Test-Path -LiteralPath $env:SPIRAL_COMPILER_DLL)) {
        throw "cells.ps1 / SPIRAL_COMPILER_DLL pins $env:SPIRAL_COMPILER_DLL, which does not exist; not building the shared compiler in its place (restore the pinned copy or unset the variable)"
    }
    $dll = if ($env:SPIRAL_COMPILER_DLL) { $env:SPIRAL_COMPILER_DLL } else { Get-SpiralCompilerDll "single-flight" }
    if (-not (Test-Path -LiteralPath $dll)) {
        Write-Host "cells.ps1 / no compiler at $dll`: scripts/build.ps1 -Mode single-flight"
        & (Join-Path $bundleScripts "build.ps1") -Mode single-flight | Out-Host
        if (-not (Test-Path -LiteralPath $dll)) { throw "cells.ps1 / the compiler build wrote no $dll" }
    }
    $packageDir = try { Get-SpiralPackageDir } catch { $null }
    [pscustomobject]@{ Dotnet = $dotnet; Dll = $dll; PackageDir = $packageDir }
}
$env:DOTNET_ROOT = $dotnetRoot
$env:SPIRAL_DOTNET = $toolchain.Dotnet
$env:SPIRAL_COMPILER_DLL = $toolchain.Dll
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR -and $toolchain.PackageDir) { $env:SPIRAL_COMPILER_PACKAGE_DIR = $toolchain.PackageDir }

$erl = (Get-Command erl -CommandType Application -ErrorAction Ignore | Select-Object -First 1).Source ?? 'erl'
$gleam = if ($env:SPIRAL_GLEAM) { $env:SPIRAL_GLEAM } else { (Get-Command gleam -CommandType Application -ErrorAction Ignore | Select-Object -First 1).Source ?? 'gleam' }
$env:ERL_LIBS = Join-Path (Get-Location) 'build/dev/erlang'
$cellsCall = 'A=[unicode:characters_to_binary(X)||X<-init:get_plain_arguments()],halt(spiral_cells@domain:cli_task(hd(A),tl(A))).'
function Start-Cells([string[]] $CellsArgs, [switch] $Quiet) {
    $argList = @('-noshell', '-pa', 'spiral-cells-notebook', '-eval', $cellsCall, '-extra') + $CellsArgs | ForEach-Object { $_ -match '\s' ? "`"$_`"" : $_ }
    $errors = "$env:ERL_CRASH_DUMP.stderr.log"; $output = $Quiet ? "$env:ERL_CRASH_DUMP.stdout.log" : $null
    $options = @{ NoNewWindow = $true; PassThru = $true; RedirectStandardError = $errors }
    if ($Quiet) { $options.RedirectStandardOutput = $output }
    $run = Start-Process $erl $argList @options
    $null = $run.Handle; $run.WaitForExit()
    if (-not $Quiet) { try { [Console]::Error.Write([IO.File]::ReadAllText($errors)) } catch { } }
    $run.ExitCode ?? 1
}
function Build-Cells {
    $null = New-Item -ItemType Directory -Force 'src/spiral_cells'
    & $env:SPIRAL_DOTNET $env:SPIRAL_COMPILER_DLL --backend Gleam spi/main.spi src/spiral_cells/domain.gleam
    if ($LASTEXITCODE) { throw "cells.ps1 / the Cells sources did not compile (exit code $LASTEXITCODE)" }
    & $gleam build
    if ($LASTEXITCODE) { throw "cells.ps1 / gleam build failed (exit code $LASTEXITCODE)" }
}
$compiled = Join-Path $env:ERL_LIBS 'spiral_cells/ebin/spiral_cells@domain.beam'
$stamp = 'build/cells_current.txt'
function Test-CellsCurrent {
    if (-not ((Test-Path -LiteralPath $compiled) -and (Test-Path -LiteralPath $stamp) -and (Test-Path 'src/spiral_cells/domain.gleam'))) { return $false }
    $built = (Get-Item -LiteralPath $stamp).LastWriteTimeUtc
    $linked = Get-Content 'spi/package.spiproj' | ForEach-Object { $_.Trim().TrimEnd('-') } | Where-Object { $_.StartsWith('..') } | ForEach-Object { Join-Path 'spi' $_ }
    $sources = Get-ChildItem (@('spi', (Join-Path (& { . (Join-Path $PSScriptRoot 'spiral_root.ps1'); Get-SpiralRoot }) 'lib/spiral')) + $linked | Where-Object { Test-Path $_ }) -File -Filter *.spi*
    -not (@($sources) + @(Get-Item 'gleam.toml', 'manifest.toml') | Where-Object { $_.LastWriteTimeUtc -gt $built } | Select-Object -First 1)
}
try {
    if (-not (Test-CellsCurrent)) {
        $checked = [DateTime]::UtcNow
        if (-not (Test-Path -LiteralPath $compiled) -or (Start-Cells @('build') -Quiet) -ne 0) {
            Write-Host 'cells.ps1 / no current compiled Cells: one full build'
            Build-Cells
        }
        Set-Content -LiteralPath $stamp 'built'
        (Get-Item -LiteralPath $stamp).LastWriteTimeUtc = $checked
    }
    $cellsExit = if ($task -eq 'build') { 0 } else { Start-Cells (@($task) + @($taskArgs)) }
} finally { Pop-Location }
exit $cellsExit
