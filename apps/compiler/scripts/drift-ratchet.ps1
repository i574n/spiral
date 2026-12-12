param(
    [string]$Package = '',
    [string]$Out = ''
)
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
if (-not $Package) { $Package = $BundleRoot }
$Package = (Resolve-Path $Package).Path
$dotnet = Resolve-SpiralDotnet
$dll = Get-SpiralCompilerDll 'single-flight'
$tools = Get-SpiralNativeTools
$libDir = (Resolve-Path (Join-Path $BundleRoot '../../lib')).Path -replace '\\', '/'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
if (-not $Out) { $Out = Join-Path ([IO.Path]::GetTempPath()) "drift-ratchet-$PID" }
$work = Join-Path $Out 'spi'
if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
New-Item -ItemType Directory -Force $Out | Out-Null
Copy-SpiralCompilerPackage $work $Package
try {
    $manifest = ConvertFrom-SpiralManifest (Get-SpiralManifestText $work)
    $manifest.PackageDir = $libDir
    $modules = @($manifest.Modules)
    if ('drift_census' -notin $modules) { throw "drift-ratchet: $Package does not register drift_census" }
    $files = @($modules | Where-Object { Test-Path (Join-Path $work "$_.spi") } | ForEach-Object { "$_.spi" })
    $tsv = (Join-Path $Out 'ratchet.tsv') -replace '\\', '/'
    $driver = @(
        ":< sm'_operators", '',
        ':= main () : i32 =',
        "    := grew = drift_census::ratchet ""$($work -replace '\\', '/')"" ""$($files -join ';')"" ""$tsv""",
        "    console::write_line (""grew "" ++# sm'::format grew)",
        '    grew')
    [IO.File]::WriteAllLines((Join-Path $work 'ratchet_driver.spi'), $driver)
    $at = [array]::IndexOf($modules, 'drift_census')
    $manifest.Modules = @($modules | Select-Object -First ($at + 1)) + @('ratchet_driver') + @($modules | Select-Object -Skip ($at + 1))
    $pj = Join-Path $work 'package.spiproj'
    if (Test-Path -LiteralPath $pj) { Remove-Item -LiteralPath $pj }
    [IO.File]::WriteAllText((Join-Path $work 'spiral.toml'), (ConvertTo-SpiralToml $manifest))
    $rs = Join-Path $Out 'ratchet.rs'
    $exe = Join-Path $Out "ratchet$(if ($IsWindows) { '.exe' })"
    Push-Location $work
    try { $log = @(& $dotnet $dll --backend Rust ratchet_driver.spi $rs 2>&1 | ForEach-Object { "$_" }) } finally { Pop-Location }
    if (-not (Test-Path $rs)) { $log | Where-Object { $_ -notmatch 'WTY-' } | Select-Object -Last 6; throw 'drift-ratchet: the census driver did not compile' }
    & $tools.Rustc -O --edition 2021 -o $exe $rs *> (Join-Path $Out 'rustc.log')
    if (-not (Test-Path $exe)) { Get-Content (Join-Path $Out 'rustc.log') | Where-Object { $_ -match '^error' } | Select-Object -First 5; throw 'drift-ratchet: rustc failed' }
    & $exe | Out-Null
    $grew = $LASTEXITCODE
    "drift-ratchet: $($files.Count) modules of $Package; $grew categories grew"
    [IO.File]::ReadAllLines($tsv) | Where-Object { $_ } | ForEach-Object { "    $($_ -replace "`t", ' | ')" }
    exit $grew
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction Ignore
}
