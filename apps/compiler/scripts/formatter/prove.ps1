param([switch]$Apply, [Parameter(Mandatory, ValueFromRemainingArguments)][string[]]$Paths)
$ErrorActionPreference = 'Stop'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = 'C:/home/git/spiral/deps/The-Spiral-Language/VS Code Plugin' }
$dotnet = "$env:LOCALAPPDATA\spiral-bin\toolchains\dotnet\dotnet.exe"
$bin = "$env:LOCALAPPDATA\spiral-bin\bin\single-flight\SpiralCompiler\Release\net11.0"
$dll = "$bin\SpiralCompiler.dll"
$identity = (Get-Content "$bin\build-identity.json" -Raw | ConvertFrom-Json).sourceSha16
$work = Join-Path ([IO.Path]::GetTempPath()) "spiral-format-prove-$PID"
$sha = { param($file) (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.Substring(0, 16) }
$headers = { param($file) @(Get-Content -LiteralPath $file | ForEach-Object { $_.Trim() } | Where-Object { $_.StartsWith('///') }) -join "`n" }
$files = @($Paths | ForEach-Object { if (Test-Path -LiteralPath $_ -PathType Container) { Get-ChildItem -LiteralPath $_ -Recurse -File -Include '*.spi', '*.spir' | ForEach-Object FullName } else { (Resolve-Path -LiteralPath $_).Path } })
$refused = 0
foreach ($file in $files) {
    $slot = Join-Path $work ([guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Force "$slot\copy" | Out-Null
    $name = Split-Path $file -Leaf
    Copy-Item -LiteralPath $file "$slot\copy\$name"
    $formatErrors = @(& $dotnet $dll format "$slot\copy\$name" 2>&1 | ForEach-Object { "$_" } | Where-Object { $_ -match '^format error: ' })
    $formatted = "$slot\copy\$name"
    if ($formatErrors.Count -gt 0) {
        $refused++
        "REFUSED $file $(& $sha $file): does-not-parse ($($formatErrors.Count) blocks); file left as written"
        $formatErrors | Select-Object -First 5 | ForEach-Object { "    $_" }
        continue
    }
    if ((& $sha $file) -eq (& $sha $formatted)) { "ALREADY-FORMATTED $file $(& $sha $file)"; continue }
    $totals = @(& $dotnet $dll format-corpus format --list "$slot\list.tsv" --out "$slot\census" $file 2>&1 | ForEach-Object { "$_".Trim() })
    $listing = @(Get-Content "$slot\list.tsv" -ErrorAction SilentlyContinue)
    $reasons = [Collections.Generic.List[string]]::new()
    if (-not ($totals -match '^files\s+parse-same\s+1$')) { $reasons.Add('parse-differs') }
    if (-not ($totals -match '^files\s+comments-same\s+1$')) { $reasons.Add('comments-differ') }
    if ($listing -match 'G1-not-idempotent') { $reasons.Add('not-idempotent') }
    if ((& $sha "$slot\census\files\$name") -ne (& $sha $formatted)) { $reasons.Add('census-output-is-not-format-output') }
    if ((& $headers $file) -ne (& $headers $formatted)) { $reasons.Add('cell-headers-moved') }
    if ($reasons.Count -gt 0) {
        $refused++
        "REFUSED $file $(& $sha $file): $($reasons -join ', '); file left as written, so a reformat here needs a re-gate"
        $listing | Where-Object { $_ -notmatch 'G7-2' } | ForEach-Object { "    $_" }
        continue
    }
    $before = & $sha $file
    $after = & $sha $formatted
    if ($Apply) { [IO.File]::WriteAllBytes($file, [IO.File]::ReadAllBytes($formatted)) }
    "LAYOUT-ONLY $file $before -> $after parse-same comments-same headers-same idempotent compiler $identity$(if (-not $Apply) { ' (check only, not written)' })"
}
Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
if ($refused -gt 0) { exit 1 }
