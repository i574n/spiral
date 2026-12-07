param([string] $On = $env:CELLS_GATE_NODE, [string] $Stage = $env:CELLS_GATE_STAGE, [string] $Dotnet = $env:CELLS_GATE_DOTNET, [string] $Dll = $env:CELLS_GATE_COMPILER_DLL)
$ErrorActionPreference = 'Stop'
if (-not $On -or -not $Stage -or -not $Dotnet -or -not $Dll) { throw 'cells-format.ps1 / set -On -Stage -Dotnet -Dll (or CELLS_GATE_NODE, CELLS_GATE_STAGE, CELLS_GATE_DOTNET, CELLS_GATE_COMPILER_DLL)' }
$c = (Resolve-Path "$PSScriptRoot/../../spi").Path; $u = [Text.UTF8Encoding]::new($false)
$tmp = Join-Path ([IO.Path]::GetTempPath()) 'cells-gate/fmt'
Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue; New-Item -ItemType Directory -Force $tmp | Out-Null
$sent = @{}; Get-ChildItem $c -Filter *.spi | ForEach-Object { $sent[$_.Name] = [IO.File]::ReadAllText($_.FullName) }
& "$PSScriptRoot/cells-up.ps1" -On $On -Remote "$Stage/cells-fmt.tgz" | Out-Null
$run = "set -e`nW=$Stage/mb-fmt; rm -rf `$W; mkdir -p `$W/out; tar -xzf $Stage/cells-fmt.tgz -C `$W 2>/dev/null`ncd `$W/apps/cells/spi`n$Dotnet $Dll format-corpus format --out `$W/out *.spi 2>&1 | grep parse-same`ncd `$W/out/files && tar -czf `$W/formatted.tgz *.spi"
$said = ssh -o BatchMode=yes $On $run
if ($LASTEXITCODE) { throw "format failed: $said" }
if ("$said" -notmatch "parse-same\s+$($sent.Count)\b") { throw "not every file parses the same: $said of $($sent.Count)" }
scp -q "${On}:$Stage/mb-fmt/formatted.tgz" "$tmp/formatted.tgz"
& tar -xzf "$tmp/formatted.tgz" -C $tmp
$n = 0
foreach ($f in $sent.Keys | Sort-Object) {
    $new = [IO.File]::ReadAllText("$tmp/$f").Replace("`r`n", "`n"); $old = $sent[$f].Replace("`r`n", "`n")
    if ($new -ceq $old) { continue }
    if ([IO.File]::ReadAllText("$c/$f") -cne $sent[$f]) { "skipped ${f}: it changed meanwhile"; continue }
    [IO.File]::WriteAllText("$c/$f", $new, $u); $n++
}
"cells-format.ps1 / $n of $($sent.Count) files formatted"