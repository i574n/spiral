param(
    [Parameter(Mandatory)] [ValidateSet('rust', 'gleam')] [string] $Backend,
    [Parameter(Mandatory)] [string] $Suite,
    [Parameter(Mandatory)] [string] $Stage,
    [string] $Compiler = "$HOME/.cache/spiral-bin/bin/single-flight/SpiralCompiler/Release/net11.0/SpiralCompiler.dll",
    [string] $RustToolchain = '',
    [int] $TimeoutSeconds = 20,
    [string] $SpiralRoot = ''
)
$ErrorActionPreference = 'Stop'
$spiral = if ($SpiralRoot) { [IO.Path]::GetFullPath($SpiralRoot) } else { [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../../..')) }
$env:SPIRAL_COMPILER_PACKAGE_DIR = Join-Path $spiral 'deps/The-Spiral-Language/VS Code Plugin'
$env:SPIRAL_LIB_ROOT = Join-Path $spiral 'lib'
$w = Join-Path $Stage "arena-$Backend"
if (Test-Path $w) { [IO.Directory]::Delete($w, $true) }
New-Item -ItemType Directory -Force (Join-Path $w 'tests'), (Join-Path $w 'build') | Out-Null
tar xzf $Suite -C (Join-Path $w 'tests')
$entry = Join-Path $spiral 'apps/kernel/replay/arena.spi'
"=== arena $Backend entry $((Get-FileHash $entry).Hash.Substring(0, 16)) suite $((Get-FileHash $Suite).Hash.Substring(0, 16)) compiler $((Get-FileHash $Compiler).Hash.Substring(0, 16))"
$build = Join-Path $w 'build'
$start = Get-Date
if ($Backend -eq 'rust') {
    $gen = Join-Path $build 'main.rs'
    $log = @(dotnet $Compiler --backend Rust $entry $gen 2>&1 | ForEach-Object { "$_" })
    "GEN rust rc=$LASTEXITCODE s=$([int]((Get-Date) - $start).TotalSeconds)"
    if ($LASTEXITCODE -ne 0) { $log | Select-Object -Last 8 | ForEach-Object { "GEN-ERR $_" }; "=== ARENA-$Backend-RED gen"; exit 1 }
    [IO.File]::WriteAllText((Join-Path $build 'Cargo.toml'), "[package]`nname = `"kernel_arena`"`nversion = `"0.0.1`"`nedition = `"2024`"`n`n[[bin]]`nname = `"kernel_arena`"`npath = `"main.rs`"`n`n[profile.release]`nopt-level = 3`n`n[workspace]`n")
    if ($RustToolchain) { Copy-Item $RustToolchain (Join-Path $build 'rust-toolchain.toml') }
    $env:CARGO_BUILD_JOBS = '4'
    $log = @(cargo build --release --manifest-path (Join-Path $build 'Cargo.toml') --target-dir (Join-Path $w 'target') 2>&1 | ForEach-Object { "$_" })
    $bin = Join-Path $w 'target/release/kernel_arena'
    $version = (rustc --version 2>&1 | Select-Object -First 1)
} else {
    New-Item -ItemType Directory -Force (Join-Path $build 'src') | Out-Null
    $gen = Join-Path $build 'src/main.gleam'
    $log = @(dotnet $Compiler --backend Gleam $entry $gen 2>&1 | ForEach-Object { "$_" })
    "GEN gleam rc=$LASTEXITCODE s=$([int]((Get-Date) - $start).TotalSeconds)"
    if ($LASTEXITCODE -ne 0) { $log | Select-Object -Last 8 | ForEach-Object { "GEN-ERR $_" }; "=== ARENA-$Backend-RED gen"; exit 1 }
    $deps = 'gleam_stdlib = ">= 1.0.5 and < 2.0.0"', 'gleam_time = ">= 1.0.0 and < 2.0.0"', 'gleam_erlang = ">= 1.3.0 and < 2.0.0"', 'gleam_otp = ">= 1.3.0 and < 2.0.0"', 'envoy = ">= 1.2.0 and < 2.0.0"', 'gleam_community_maths = ">= 2.0.2 and < 3.0.0"', 'gtempo = ">= 7.4.0 and < 8.0.0"'
    [IO.File]::WriteAllText((Join-Path $build 'gleam.toml'), "name = `"main`"`ntarget = `"erlang`"`n`n[dependencies]`n$($deps -join "`n")`n")
    Push-Location $build
    try { $log = @(gleam export erlang-shipment 2>&1 | ForEach-Object { "$_" }) } finally { Pop-Location }
    $bin = Join-Path $w 'run-gleam'
    [IO.File]::WriteAllText($bin, "#!/usr/bin/env bash`nexec '$build/build/erlang-shipment/entrypoint.sh' run`n")
    chmod +x $bin
    $version = "gleam $((gleam --version 2>&1) -join ' ') erts $((erl -noshell -eval 'io:format("~s", [erlang:system_info(version)]), halt().' 2>&1) -join ' ')"
}
$rc = $LASTEXITCODE
"BUILD $Backend rc=$rc s=$([int]((Get-Date) - $start).TotalSeconds)"
if ($rc -ne 0) { $log | Where-Object { $_ -match 'error' } | Select-Object -First 12 | ForEach-Object { "BUILD-ERR $_" }; "=== ARENA-$Backend-RED build"; exit 1 }
"=== ours-$Backend version: $version"
$right = 0; $wrong = 0; $declined = 0; $total = 0
$tests = Join-Path $w 'tests'
foreach ($f in Get-ChildItem $tests -Recurse -Filter '*.ndjson' | Sort-Object { $_.FullName.Substring($tests.Length + 1).Replace('\', '/') } -CaseSensitive) {
    $rel = $f.FullName.Substring($tests.Length + 1).Replace('\', '/')
    $want = if ($rel -like 'good/*') { 'ACCEPT' } else { 'REJECT' }
    $t0 = Get-Date
    $code = [int](bash -c '/usr/bin/time -f %M -o "$4" timeout "$5" "$1" < "$2" > "$3" 2>/dev/null; echo $?' _ $bin $f.FullName "$w/out.txt" "$w/time.out" $TimeoutSeconds | Select-Object -Last 1)
    $ms = [int]((Get-Date) - $t0).TotalMilliseconds
    $kb = 0; if (Test-Path "$w/time.out") { [int]::TryParse(((Get-Content "$w/time.out" -Tail 1) -replace '[^0-9]', ''), [ref]$kb) | Out-Null }
    $first = ((Get-Content "$w/out.txt" -Raw -ErrorAction Ignore) ?? '').Trim() -split '\s+' | Select-Object -First 1
    $got = switch ($code) { 0 { if ($first -in 'ACCEPT', 'REJECT', 'DECLINE') { $first } else { 'ERROR' } } 124 { 'TIMEOUT' } default { 'ERROR' } }
    $total++
    if ($got -eq $want) { $right++ } elseif ($got -in 'ACCEPT', 'REJECT') { $wrong++ } else { $declined++ }
    "ROW ours-$Backend $rel want=$want got=$got rc=$code ms=$ms mb=$([int]($kb / 1024))"
}
"TOTAL ours-$Backend tests=$total right=$right wrong=$wrong declined=$declined s=$([int]((Get-Date) - $start).TotalSeconds)"
"=== ARENA-$Backend-DONE"
