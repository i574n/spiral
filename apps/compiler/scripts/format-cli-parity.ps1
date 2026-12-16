param([string] $Root = 'lib/spiral', [string] $Out = '', [string] $Pattern = '*.spi')
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
Set-StrictMode -Off
if (-not $Out) { $Out = Join-Path ([IO.Path]::GetTempPath()) "format-cli-parity-$PID" }
$Out = $Out -replace '\\', '/'
if (Test-Path -LiteralPath $Out) { Remove-Item -LiteralPath $Out -Recurse -Force }
New-Item -ItemType Directory -Force $Out | Out-Null
$dotnet = Resolve-SpiralDotnet
$dll = Get-SpiralCompilerDll 'single-flight'
$tools = Get-SpiralNativeTools
$repo = (Resolve-Path (Join-Path $BundleRoot '../..')).Path -replace '\\', '/'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
$env:SPIRAL_LIB_ROOT = "$repo/lib"
$work = "$Out/spi"
Copy-SpiralCompilerPackage $work
$manifest = ConvertFrom-SpiralManifest (Get-SpiralManifestText $work)
$manifest.PackageDir = "$repo/lib"
if (Test-Path -LiteralPath "$work/package.spiproj") { Remove-Item -LiteralPath "$work/package.spiproj" }
[IO.File]::WriteAllText("$work/spiral.toml", (ConvertTo-SpiralToml $manifest))
$files = @(Get-ChildItem -LiteralPath "$repo/$Root" -Recurse -File -Filter $Pattern | Sort-Object FullName)
if ($files.Count -eq 0) { "VOID: $Root has no $Pattern files, so there is nothing to compare"; exit 75 }
$corpus = [Text.StringBuilder]::new()
foreach ($f in $files) { [void] $corpus.Append((Get-FileHash -LiteralPath $f.FullName).Hash) }
$digest = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::ASCII.GetBytes($corpus.ToString()))).Substring(0, 16)
"PREFLIGHT F# compiler $((Get-Content (Join-Path (Split-Path $dll) 'build-identity.json') -Raw | ConvertFrom-Json).sourceSha16) | format_cli.spi $((Get-FileHash "$work/format_cli.spi").Hash.Substring(0, 16)) | $($files.Count) files of $Root $digest"

function Build-Cli([string] $tag) {
    Push-Location $work
    try { $log = & $dotnet $dll --backend Rust format_cli.spi "$Out/$tag.rs" 2>&1 } finally { Pop-Location }
    if (-not (Test-Path "$Out/$tag.rs")) { throw "format-cli-parity: the $tag program did not compile$([Environment]::NewLine)$(($log | Where-Object { "$_" -notmatch 'WTY-' } | Select-Object -Last 6) -join [Environment]::NewLine)" }
    $exe = "$Out/$tag$(if ($IsWindows) { '.exe' })"
    $log = & $tools.Rustc -C opt-level=3 -C lto=thin -C codegen-units=1 --edition 2021 -A warnings -o $exe "$Out/$tag.rs" 2>&1
    if (-not (Test-Path $exe)) { throw "format-cli-parity: rustc failed for $tag$([Environment]::NewLine)$(($log | Where-Object { "$_" -match '^error' } | Select-Object -First 4) -join [Environment]::NewLine)" }
    $exe
}
function New-Corpus([string] $name) {
    $dir = "$Out/$name"
    if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
    $i = 0
    foreach ($f in $files) {
        $i++
        $to = "$dir/$([IO.Path]::GetRelativePath("$repo/$Root", $f.FullName) -replace '\\', '/')"
        New-Item -ItemType Directory -Force (Split-Path $to) | Out-Null
        $text = [IO.File]::ReadAllText($f.FullName)
        if ($i % 2 -eq 0) { $text = $text.Replace(' = ', '  =  ').Replace(', ', ' ,  ') }
        [IO.File]::WriteAllText($to, $text)
    }
    $dir
}
function Invoke-Both([string[]] $options) {
    $a = New-Corpus 'fsharp'
    $b = New-Corpus 'spiral'
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $fs = @(& $dotnet $dll format @options $a 2>&1 | ForEach-Object { "$_".Replace($a, '<root>') -replace '\\', '/' }); $fc = $LASTEXITCODE
    $script:fsSeconds = $watch.Elapsed.TotalSeconds; $watch.Restart()
    $sp = @(& $exe @options $b 2>&1 | ForEach-Object { "$_".Replace($b, '<root>') -replace '\\', '/' }); $sc = $LASTEXITCODE
    $script:spSeconds = $watch.Elapsed.TotalSeconds
    $lines = @(Compare-Object @('-'; $fs) @('-'; $sp) -CaseSensitive)
    $bytes = @($files | ForEach-Object { $r = [IO.Path]::GetRelativePath("$repo/$Root", $_.FullName); if ((Get-FileHash "$a/$r").Hash -ne (Get-FileHash "$b/$r").Hash) { $r } })
    [pscustomobject]@{ Lines = $lines; Bytes = $bytes; FsExit = $fc; SpExit = $sc; Messages = $fs.Count }
}
$exe = Build-Cli 'cli'
$bad = 0
foreach ($options in @(, @('--check')), @(, @())) {
    $o = @($options | ForEach-Object { $_ } | Where-Object { $_ })
    $r = Invoke-Both $o
    $name = if ($o) { $o -join ' ' } else { 'rewrite' }
    "$($name.ToUpper()) $($r.Messages) messages, $($r.Lines.Count) different; $($r.Bytes.Count) of $($files.Count) files differ; exit F# $($r.FsExit), Spiral $($r.SpExit); F# $([math]::Round($fsSeconds, 1)) s, Spiral $([math]::Round($spSeconds, 1)) s"
    $r.Lines | Select-Object -First 4 | ForEach-Object { "    $($_.SideIndicator) $($_.InputObject)" }
    $r.Bytes | Select-Object -First 4 | ForEach-Object { "    bytes differ: $_" }
    if ($r.Lines.Count -or $r.Bytes.Count -or $r.FsExit -ne $r.SpExit) { $bad++ }
}
$piped = 0
foreach ($f in $files | Where-Object { $_.Length -lt 60000 } | Select-Object -First 12) {
    $in = "$Out/fsharp-in$($f.Extension)"
    [IO.File]::WriteAllText($in, [IO.File]::ReadAllText($f.FullName).Replace(' = ', '  =  '))
    Start-Process -FilePath $dotnet -ArgumentList "`"$dll`" format --stdin --path x$($f.Extension)" -RedirectStandardInput $in -RedirectStandardOutput "$Out/a.txt" -NoNewWindow -Wait
    Start-Process -FilePath $exe -ArgumentList '--stdin', '--path', "x$($f.Extension)" -RedirectStandardInput $in -RedirectStandardOutput "$Out/b.txt" -NoNewWindow -Wait
    if ((Get-FileHash "$Out/a.txt").Hash -ne (Get-FileHash "$Out/b.txt").Hash) { $piped++; "    stdin differs: $($f.Name)" }
}
"STDIN $piped of 12 files differ"
$outIn = New-Corpus 'out-in'
$outFiles = @(Get-ChildItem -LiteralPath $outIn -Recurse -File -Filter $Pattern | Sort-Object FullName | ForEach-Object { $_.FullName -replace '\\', '/' })
$fsOut = @(& $dotnet $dll format-corpus format --split-literals --out "$Out/out-fsharp" @outFiles 2>&1 | ForEach-Object { "$_" }); $fsOutExit = $LASTEXITCODE
$spOut = @(& $exe --out "$Out/out-spiral" @outFiles 2>&1 | ForEach-Object { "$_" }); $spOutExit = $LASTEXITCODE
$written = @(Get-ChildItem -LiteralPath "$Out/out-fsharp" -Recurse -File -ErrorAction SilentlyContinue)
$outDiffer = @($written | Where-Object { $r = [IO.Path]::GetRelativePath("$Out/out-fsharp", $_.FullName); -not (Test-Path -LiteralPath "$Out/out-spiral/$r") -or (Get-FileHash $_.FullName).Hash -ne (Get-FileHash "$Out/out-spiral/$r").Hash })
$spWritten = @(Get-ChildItem -LiteralPath "$Out/out-spiral" -Recurse -File -ErrorAction SilentlyContinue).Count
$fsSame = ($fsOut | Where-Object { $_ -match "`tparse-same`t(\d+)" } | ForEach-Object { [int]$Matches[1] } | Measure-Object -Sum).Sum
$spSame = ($spOut | Where-Object { $_ -match "`tparse-same`t(\d+)" } | ForEach-Object { [int]$Matches[1] } | Measure-Object -Sum).Sum
"OUT $($written.Count) files written by F#, $spWritten by Spiral, $($outDiffer.Count) differ; parse-same F# $fsSame, Spiral $spSame; exit F# $fsOutExit, Spiral $spOutExit"
$outDiffer | Select-Object -First 4 | ForEach-Object { "    out bytes differ: $([IO.Path]::GetRelativePath("$Out/out-fsharp", $_.FullName))" }
if ($written.Count -eq 0 -or $outDiffer.Count -or $spWritten -ne $written.Count -or $fsSame -ne $spSame -or $fsOutExit -ne $spOutExit) { $bad++ }
$text = [IO.File]::ReadAllText("$work/format_cli.spi")
$right = '"would change: "'
if ([regex]::Matches($text, [regex]::Escape($right)).Count -ne 1) { throw 'format-cli-parity: the planted mistake has no place to go' }
[IO.File]::WriteAllText("$work/format_cli.spi", $text.Replace($right, '"would changes: "'))
$exe = Build-Cli 'mutant'
$mutant = Invoke-Both @('--check')
"MUTANT (one word spelled differently) changes $($mutant.Lines.Count) messages, which must be above 0"
$green = $bad -eq 0 -and $piped -eq 0 -and $mutant.Lines.Count -gt 0
"VERDICT $(if ($green) { 'GREEN' } else { 'RED' })"
exit $(if ($green) { 0 } else { 1 })
