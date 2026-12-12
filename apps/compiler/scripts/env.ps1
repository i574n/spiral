$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 3.0

$script:BundleRoot = Split-Path $PSScriptRoot -Parent
function Copy-SpiralCompilerPackage([string] $Dest, [string] $From = $script:BundleRoot) {
    $proj = Join-Path $From 'package.spiproj'
    $modules = [Collections.Generic.List[string]]::new(); $inModules = $false
    foreach ($line in [IO.File]::ReadAllLines($proj)) {
        if ($line -match '^modules:\s*$') { $inModules = $true; continue }
        if ($inModules) { if ($line -match '^\s+(\S+)\s*$') { $modules.Add($Matches[1]) } else { $inModules = $false } }
    }
    if (-not $modules.Count) { throw "Copy-SpiralCompilerPackage: no modules listed in $proj" }
    New-Item -ItemType Directory -Force $Dest | Out-Null
    Copy-Item -LiteralPath $proj $Dest
    foreach ($m in $modules) { Get-ChildItem -LiteralPath $From -File -Filter "$m.*" | Copy-Item -Destination $Dest }
}

function Get-SpiralCacheDir {
    $dir =
        if ($env:SPIRAL_BIN_CACHE_DIR) { $env:SPIRAL_BIN_CACHE_DIR }
        elseif ($IsWindows) { Join-Path $env:LOCALAPPDATA 'spiral-bin' }
        else { Join-Path $HOME '.cache/spiral-bin' }
    New-Item -ItemType Directory -Force $dir | Out-Null
    (Resolve-Path $dir).Path
}

function Get-SpiralDetRoot {
    $dir =
        if ($env:SPIRAL_DET_ROOT) { $env:SPIRAL_DET_ROOT }
        elseif ($IsWindows) { 'C:\home\spiral-cache' }
        else { Join-Path $HOME 'spiral-cache' }
    New-Item -ItemType Directory -Force $dir | Out-Null
    (Resolve-Path $dir).Path
}

function ConvertTo-SpiralMode([string]$Mode) {
    switch -Regex ($Mode) {
        '^(sf|single|single-flight)$' { 'single-flight' }
        '^(hs|hopacsota)$' { 'hopacsota' }
        default { throw "unknown mode '$Mode' (use single-flight or hopacsota)" }
    }
}

function Get-SpiralCoreSource([string]$Mode) {
    [void](ConvertTo-SpiralMode $Mode)
    Join-Path $BundleRoot 'spiral_compiler.fs'
}

function Get-SpiralCoreProjection([string]$Mode, [string]$Destination, [string]$Source, [string[]]$KeepDefines = @()) {
    $hopacsota = (ConvertTo-SpiralMode $Mode) -eq 'hopacsota'
    $text = [IO.File]::ReadAllText($(if ($Source) { $Source } else { Get-SpiralCoreSource $Mode }))
    $out = [Text.StringBuilder]::new($text.Length)
    $depth = 0
    $ours = [Collections.Generic.List[object]]::new()
    foreach ($line in [regex]::Split($text, '(?<=\n)')) {
        if ($line.Length -eq 0) { continue }
        $bare = $line.TrimEnd("`r", "`n")
        if ($bare -ceq '#if SPIRAL_CORE_HOPACSOTA' -and $KeepDefines -notcontains 'hopacsota') { $depth++; $ours.Add(@($depth, $true, $hopacsota)); continue }
        if ($ours.Count -and $depth -eq $ours[$ours.Count - 1][0] -and ($bare -ceq '#else' -or $bare -ceq '#endif')) {
            if ($bare -ceq '#else') { $ours[$ours.Count - 1] = @($depth, $false, $ours[$ours.Count - 1][2]) } else { $ours.RemoveAt($ours.Count - 1); $depth-- }
            continue
        }
        if ($line -match '^\s*#if\b') { $depth++ } elseif ($line -match '^\s*#endif\b') { $depth-- }
        $keep = $true
        foreach ($block in $ours) { if ($block[1] -ne $block[2]) { $keep = $false; break } }
        if ($keep) { [void]$out.Append($line) }
    }
    if ($ours.Count) { throw 'unterminated #if SPIRAL_CORE_HOPACSOTA block in the core' }
    New-Item -ItemType Directory -Force (Split-Path $Destination) | Out-Null
    [IO.File]::WriteAllText($Destination, $out.ToString())
    $Destination
}

function Test-DotnetHasSdk11([string]$Dotnet) {
    try { (& $Dotnet --list-sdks 2>$null) -match '^11\.' } catch { $false }
}

function Resolve-SpiralDotnet {
    $exe = if ($IsWindows) { 'dotnet.exe' } else { 'dotnet' }
    $candidates = @()
    if ($env:SPIRAL_DOTNET) { $candidates += $env:SPIRAL_DOTNET }
    $candidates += Join-Path (Get-SpiralCacheDir) "toolchains/dotnet/$exe"
    $sharedCache = if ($IsWindows) { Join-Path $env:LOCALAPPDATA 'spiral-bin' } else { Join-Path $HOME '.cache/spiral-bin' }
    $candidates += Join-Path $sharedCache "toolchains/dotnet/$exe"
    $onPath = Get-Command dotnet -ErrorAction SilentlyContinue
    if ($onPath) { $candidates += $onPath.Source }
    foreach ($candidate in $candidates) {
        if ((Test-Path $candidate) -and (Test-DotnetHasSdk11 $candidate)) {
            $env:DOTNET_ROOT = Split-Path $candidate -Parent
            $env:DOTNET_CLI_TELEMETRY_OPTOUT = '1'
            $env:DOTNET_NOLOGO = '1'
            $env:DOTNET_SKIP_FIRST_TIME_EXPERIENCE = '1'
            return $candidate
        }
    }
    throw "No .NET 11 SDK found. Run scripts/install-dotnet.ps1 (installs into the cache dir) or set SPIRAL_DOTNET."
}

function Resolve-SpiralTool([string]$Name, [string[]]$Candidates) {
    foreach ($candidate in $Candidates) {
        if (-not $candidate) { continue }
        $command = Get-Command $candidate -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($command) { return $command.Source }
    }
    $null
}

function Get-SpiralRustPin([string]$Rustc = (Get-Command rustc -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1).Source) {
    if (-not $Rustc -or -not (Get-ChildItem -LiteralPath (Split-Path $Rustc) -Filter 'rustup*' -File -ErrorAction SilentlyContinue | Where-Object { $_.BaseName -eq 'rustup' })) { return @() }
    $toolchain = Join-Path $PSScriptRoot '../../../rust-toolchain.toml'
    $channel = Select-String -LiteralPath $toolchain -Pattern '^\s*channel\s*=\s*"([^"]+)"' | Select-Object -First 1
    if (-not $channel) { throw "$toolchain has no channel line; it is generated from i574n.github/scripts/pins/pins.spi" }
    @("+$($channel.Matches[0].Groups[1].Value)")
}

function Get-SpiralNativeTools {
    [pscustomobject]@{
        CC = Resolve-SpiralTool 'cc' @($env:SPIRAL_CC, 'gcc', 'clang', 'cc')
        Rustc = Resolve-SpiralTool 'rustc' @($env:SPIRAL_RUSTC, 'rustc')
        Fpc = Resolve-SpiralTool 'fpc' @($env:SPIRAL_FPC, 'fpc')
        Zig = Resolve-SpiralTool 'zig' @($env:SPIRAL_ZIG, 'zig')
        Wasmtime = Resolve-SpiralTool 'wasmtime' @($env:SPIRAL_WASMTIME, (Join-Path $HOME 'scoop/apps/wasmtime/current/wasmtime.exe'), 'wasmtime', $(if ($env:ProgramFiles) { Join-Path $env:ProgramFiles 'Wasmtime/bin/wasmtime.exe' }), (Join-Path $HOME '.wasmtime/bin/wasmtime'))
        WgslRun = @($env:SPIRAL_WGSL_RUN, (Join-Path (Get-SpiralCacheDir) 'toolchains/wgsl-run/release/spiral-wgsl.exe'), (Join-Path (Get-SpiralCacheDir) 'toolchains/wgsl-run/release/spiral-wgsl')) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
        Naga = Resolve-SpiralTool 'naga' @($env:SPIRAL_NAGA, (Join-Path $HOME '.cargo/bin/naga.exe'), (Join-Path $HOME '.cargo/bin/naga'), 'naga')
        QasmRun = @($env:SPIRAL_QASM_RUN, (Join-Path (Get-SpiralCacheDir) 'toolchains/qasm-run/qasm-run.exe'), (Join-Path (Get-SpiralCacheDir) 'toolchains/qasm-run/qasm-run')) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
        Cider = @($env:SPIRAL_CIDER, (Join-Path (Get-SpiralCacheDir) 'toolchains/calyx-src/target/release/cider.exe'), (Join-Path (Get-SpiralCacheDir) 'toolchains/calyx-src/target/release/cider')) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
        Auxin = @($env:SPIRAL_AUXIN, (Join-Path (Get-SpiralCacheDir) 'toolchains/calyx-src/target/release/auxin.exe'), (Join-Path (Get-SpiralCacheDir) 'toolchains/calyx-src/target/release/auxin')) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
        CalyxRoot = @($env:SPIRAL_CALYX_ROOT, (Join-Path (Get-SpiralCacheDir) 'toolchains/calyx-src')) | Where-Object { $_ -and (Test-Path (Join-Path $_ 'primitives/core.futil')) } | Select-Object -First 1
        Kotlinc = @($env:SPIRAL_KOTLINC, (Join-Path $HOME 'scoop/apps/kotlin/current/bin/kotlinc.bat'), (Join-Path (Get-SpiralCacheDir) 'toolchains/kotlinc/bin/kotlinc.bat'), (Join-Path (Get-SpiralCacheDir) 'toolchains/kotlinc/bin/kotlinc')) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
        Java = Resolve-SpiralTool 'java' @($env:SPIRAL_JAVA, (Join-Path $HOME 'scoop/apps/temurin25-jdk/current/bin/java.exe'), (Join-Path $HOME 'scoop/apps/temurin-jdk/current/bin/java.exe'), 'java')
        Swiftc = Resolve-SpiralTool 'swiftc' @($env:SPIRAL_SWIFTC, 'swiftc', $(if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'Programs/Swift/Toolchains/6.4.0+Asserts/usr/bin/swiftc.exe' }))
        SwiftSdk = @($env:SPIRAL_SWIFT_SDK, $(if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'Programs/Swift/Platforms/6.4.0/Windows.platform/Developer/SDKs/Windows.sdk' })) | Where-Object { $_ -and (Test-Path (Join-Path $_ 'usr/lib/swift/windows/x86_64/swiftCore.lib')) } | Select-Object -First 1
        SwiftRuntime = @($env:SPIRAL_SWIFT_RUNTIME, $(if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'Programs/Swift/Runtimes/6.4.0/usr/bin' })) | Where-Object { $_ -and (Test-Path (Join-Path $_ 'swiftCore.dll')) } | Select-Object -First 1
        Lean = Resolve-SpiralTool 'lean' @($env:SPIRAL_LEAN, 'lean', $(if ($env:ELAN_HOME) { Join-Path $env:ELAN_HOME 'bin/lean' }), (Join-Path $HOME '.elan/bin/lean'), (Join-Path $HOME 'scoop/persist/elan/.elan/bin/lean'))
        Gleam = Resolve-SpiralTool 'gleam' @($env:SPIRAL_GLEAM, $(if ($IsWindows) { Join-Path (Get-SpiralCacheDir) 'toolchains/gleam-bigstack/gleam.exe' }), 'gleam')
        Erl = Resolve-SpiralTool 'erl' @($env:SPIRAL_ERL, (Join-Path $HOME 'scoop/apps/erlang/current/bin/erl'), 'erl')
        Lua = Resolve-SpiralTool 'lua' @($env:SPIRAL_LUA, 'lua', 'luajit')
        Bun = Resolve-SpiralTool 'bun' @($env:SPIRAL_BUN, 'bun')
        Tsc = @($env:SPIRAL_TSC, (Join-Path (Get-SpiralCacheDir) 'toolchains/tsc/lib/tsc.exe'), (Join-Path (Get-SpiralCacheDir) 'toolchains/tsc/lib/tsc')) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
        Dotnet = $(try { Resolve-SpiralDotnet } catch { $null })
        BendMain = @($env:SPIRAL_BEND_MAIN, (Join-Path (Get-SpiralCacheDir) 'toolchains/bend/bend2/main.ts'), $(if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'spiral-bin/toolchains/bend/bend2/main.ts' })) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
        Python = Resolve-SpiralTool 'python' @($env:SPIRAL_PYTHON, (Join-Path $HOME 'scoop/apps/python/current/python.exe'), 'python', 'python3')
    }
}

if (-not $env:SPIRAL_CODEGEN_RUNTIME_DIR) {
    $env:SPIRAL_CODEGEN_RUNTIME_DIR = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../runtime'))
}

function Get-SpiralCompilerDll([string]$Mode, [string]$Configuration = 'Release') {
    if ($env:SPIRAL_COMPILER_DLL) { return $env:SPIRAL_COMPILER_DLL }
    $mode = ConvertTo-SpiralMode $Mode
    Join-Path (Get-SpiralCacheDir) "bin/$mode/SpiralCompiler/$Configuration/net11.0/SpiralCompiler.dll"
}

function Get-SpiralCompilerCommand([string]$Mode = 'single-flight', [string]$Configuration = 'Release') {
    if ($env:SPIRAL_COMPILER) {
        if (-not (Test-Path -LiteralPath $env:SPIRAL_COMPILER -PathType Leaf)) { throw "SPIRAL_COMPILER names no file: $env:SPIRAL_COMPILER" }
        return [pscustomobject]@{ Program = (Resolve-Path -LiteralPath $env:SPIRAL_COMPILER).Path; Arguments = @(); Source = 'SPIRAL_COMPILER' }
    }
    $dll = Get-SpiralCompilerDll $Mode $Configuration
    [pscustomobject]@{ Program = Resolve-SpiralDotnet; Arguments = @($dll); Source = $(if ($env:SPIRAL_COMPILER_DLL) { 'SPIRAL_COMPILER_DLL' } else { 'installed build' }) }
}

function Invoke-SpiralCompiler {
    $command = Get-SpiralCompilerCommand
    & $command.Program @($command.Arguments) @args
}

function Get-SpiralBaselinePath { if ($env:SPIRAL_BASELINE_FILE) { $env:SPIRAL_BASELINE_FILE } else { Join-Path (Get-SpiralCacheDir) 'baseline/EXPECTED.tsv' } }
function Get-SpiralScoreboardPath([string]$Mode) { Join-Path (Get-SpiralCacheDir) "scoreboards/$(ConvertTo-SpiralMode $Mode).tsv" }

function Get-SpiralPackageDir {
    $candidates = @(
        $env:SPIRAL_COMPILER_PACKAGE_DIR,
        (Join-Path $BundleRoot '../../deps/The-Spiral-Language/VS Code Plugin')
    )
    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-SpiralManifest (Join-Path $candidate 'core'))) { return (Resolve-Path $candidate).Path }
    }
    throw 'The-Spiral-Language core package not found: run scripts/init.ps1 (clones it to deps/The-Spiral-Language) or set SPIRAL_COMPILER_PACKAGE_DIR.'
}

function Get-SpiralLibDir {
    $cache = Get-SpiralCacheDir
    $lib = Join-Path $cache 'lib'
    if (-not (Test-Path (Join-Path $lib 'Hopac.dll'))) {
        $dotnet = Resolve-SpiralDotnet
        & $dotnet build (Join-Path $BundleRoot 'dotnet/lib/Dependencies.fsproj') -c Release -nologo -v:q "-p:SpiralCacheDir=$cache" | Out-Host
        if ($LASTEXITCODE -ne 0) { throw 'building the dependency directory failed' }
    }
    (Resolve-Path $lib).Path
}

function Test-SpiralManifest([string]$Dir) {
    (Test-Path -LiteralPath (Join-Path $Dir 'spiral.toml')) -or (Test-Path -LiteralPath (Join-Path $Dir 'package.spiproj'))
}

function Get-SpiralManifestText([string]$Dir) {
    if (-not (Test-Path -LiteralPath (Join-Path $Dir 'spiral.toml'))) { return Get-Content -Raw -LiteralPath (Join-Path $Dir 'package.spiproj') }
    $text = & (Resolve-SpiralDotnet) (Get-SpiralCompilerDll 'single-flight') --resolve-manifest $Dir 2>$null | Out-String
    if ($LASTEXITCODE) { throw "--resolve-manifest failed for $Dir" }
    $text
}

function ConvertFrom-SpiralManifest([string]$Text) {
    $lines = $Text.Replace("`r`n", "`n") -split "`n"
    $dir = ''; $packages = [Collections.Generic.List[string]]::new(); $modules = [Collections.Generic.List[string]]::new(); $section = ''
    foreach ($line in $lines) {
        if ($line -match '^packageDir:\s*(.*)$') { $dir = $Matches[1].Trim(); $section = ''; continue }
        if ($line -match '^(packages|modules):\s*$') { $section = $Matches[1]; continue }
        if ($line -match '^\S') { $section = ''; continue }
        if ($section -and $line.Trim()) {
            if ($section -eq 'packages') { $packages.Add($line.Trim()) } else { $modules.Add($(if ($line.StartsWith('    ')) { $line.Substring(4).TrimEnd() } else { $line.Trim() })) }
        }
    }
    [pscustomobject]@{ PackageDir = $dir; Packages = @($packages); Modules = @($modules) }
}

function ConvertTo-SpiralToml([pscustomobject]$Manifest) {
    $out = [Collections.Generic.List[string]]::new()
    if ($Manifest.PackageDir) { $out.Add("packageDir = '$($Manifest.PackageDir)'") }
    if (@($Manifest.Packages).Count) { $out.Add('packages = [' + ((@($Manifest.Packages) | ForEach-Object { "'$_'" }) -join ', ') + ']') }
    if (@($Manifest.Modules).Count) { $out.Add("modules = '''"); foreach ($m in $Manifest.Modules) { $out.Add($m) }; $out.Add("'''") }
    ($out -join "`n") + "`n"
}

function Set-SpiralWorkManifest([string]$Dir, [string]$PackageDir, [string[]]$Append = @()) {
    $manifest = ConvertFrom-SpiralManifest (Get-SpiralManifestText $Dir)
    $manifest.PackageDir = $PackageDir
    $manifest.Modules = @($manifest.Modules) + @($Append | Where-Object { $_ })
    $old = Join-Path $Dir 'package.spiproj'
    if (Test-Path -LiteralPath $old) { Remove-Item -LiteralPath $old }
    [IO.File]::WriteAllText((Join-Path $Dir 'spiral.toml'), (ConvertTo-SpiralToml $manifest))
}

function Get-FileSha256([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return '' }
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Get-TextSha256([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return '' }
    $text = [IO.File]::ReadAllText($Path) -replace "`r`n", "`n"
    $text = ($text -split "`n" | ForEach-Object { $_.TrimEnd() }) -join "`n"
    $bytes = [Text.Encoding]::UTF8.GetBytes($text.TrimEnd())
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
}
