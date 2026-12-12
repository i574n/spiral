param([string] $Out = '', [int] $TimeoutSec = 120)
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
Set-StrictMode -Off
if (-not $Out) { $Out = Join-Path ([IO.Path]::GetTempPath()) "feature-parity-compile-$PID" }
if (Test-Path -LiteralPath $Out) { Remove-Item -LiteralPath $Out -Recurse -Force }
New-Item -ItemType Directory -Force $Out | Out-Null
$dotnet = Resolve-SpiralDotnet
$dll = Get-SpiralCompilerDll 'single-flight'
$repo = (Resolve-Path (Join-Path $BundleRoot '../..')).Path -replace '\\', '/'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
$env:SPIRAL_LIB_ROOT = "$repo/lib"
$samples = @{ Export = 'export'; Printf = 'printf'; Global = 'global'; ArrayLiteral = 'array_literal'; PrimToString = 'prim_to_string' }
$extension = @{ Fsharp = 'fsx'; C = 'c'; Rust = 'rs'; Pascal = 'pas'; Zig = 'zig'; Wasm = 'wat'; Wgsl = 'wgsl'; Lean = 'lean'; Bend = 'bend'; Gleam = 'gleam'; Lua = 'lua'; TypeScript = 'ts'; Cpp = 'cpp'; Python = 'py'; 'Cpp + Cuda' = 'cpp'; 'Python + Cuda' = 'py' }
$coreBackend = @{ Cpp = 'Cpp + Cuda'; Python = 'Python + Cuda' }
$table = @(& $dotnet $dll feature-parity 2>&1 | ForEach-Object { "$_" } | Select-Object -Skip 1 | ForEach-Object { $f, $b, $s = $_.Split("`t"); [pscustomobject]@{ Feature = $f; Backend = $b; Support = $s } } | Where-Object { $_.Support -in 'Supported', 'Unsupported' })
$identity = Join-Path (Split-Path $dll) 'build-identity.json'
$compilerId = if (Test-Path -LiteralPath $identity) { (Get-Content $identity -Raw | ConvertFrom-Json).sourceSha16 } else { "dll $((Get-FileHash -LiteralPath $dll).Hash.Substring(0, 16))" }
"PREFLIGHT compiler $compilerId | $($table.Count) classified cells"
$wrong = [Collections.Generic.List[string]]::new()
$unchecked = [Collections.Generic.List[string]]::new()
$checked = 0; $unsupportedBuilt = 0
foreach ($cell in $table) {
    $name = $samples[$cell.Feature]; $ext = $extension[$cell.Backend]
    if (-not $name -or -not $ext) { $unchecked.Add("$($cell.Feature) on $($cell.Backend)"); continue }
    $dir = Join-Path $BundleRoot "tests/feature-parity/$name"
    $target = "$Out/$name-$($cell.Backend -replace '[^A-Za-z]', '').$ext"
    $backend = if ($coreBackend.ContainsKey($cell.Backend)) { $coreBackend[$cell.Backend] } else { $cell.Backend }
    Push-Location $dir
    try { $text = (& $dotnet $dll --backend $backend main.spi $target 2>&1 | ForEach-Object { "$_" }) -join "`n" } finally { Pop-Location }
    $built = (Test-Path -LiteralPath $target) -and (Get-Item -LiteralPath $target).Length -gt 0
    $warned = $text -match "WFEAT-Unsupported: $($cell.Feature) is not supported on the"
    $refused = $text -match "doesn't support the operation"
    $checked++
    $row = "{0,-12} {1,-10} {2,-11} built={3} warned={4} refused={5}" -f $cell.Feature, $cell.Backend, $cell.Support, $built, $warned, $refused
    $row
    if ($cell.Support -eq 'Supported' -and (-not $built -or $warned -or $refused)) {
        $first = ($text -split "`n" | Where-Object { $_ -match 'error|Error|WFEAT' } | Select-Object -First 1)
        $wrong.Add("the table says $($cell.Feature) works on $($cell.Backend), but tests/feature-parity/$name does not compile cleanly there: $first")
    }
    if ($cell.Support -eq 'Unsupported') {
        if (-not ($warned -or $refused)) { $wrong.Add("the table says $($cell.Feature) is unsupported on $($cell.Backend), but the compiler neither warns nor refuses tests/feature-parity/$name there") }
        if ($built -and -not $refused) { $unsupportedBuilt++ }
    }
}
$wrong
if ($unchecked.Count) { "no sample or extension for: $($unchecked -join '; ')" }
"feature-parity-compile cells=$($table.Count) checked=$checked contradicted=$($wrong.Count) unsupported-but-emitted=$unsupportedBuilt unchecked=$($unchecked.Count)"
if ($checked -eq 0) { 'feature-parity-compile NOT-RUN: no classified cell was compiled'; exit 75 }
if ($wrong.Count) { exit 1 }
