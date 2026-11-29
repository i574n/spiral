param(
    [Parameter(Mandatory)] [string]$SpiralRoot,
    [Parameter(Mandatory)] [string]$OutDir,
    [string]$WordList = '/usr/share/dict/words',
    [int]$Samples = 31,
    [int]$Cpu = -1
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $OutDir | Out-Null
$ids = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
$pattern = '(?m)^\s*(?:(?:inl|let|nominal|union|type|prototype|instance)\s+(?:rec\s+)?|:[=~#]\s+)([A-Za-z_][A-Za-z0-9_]*)'
$libFiles = @(Get-ChildItem -LiteralPath (Join-Path $SpiralRoot 'lib/spiral') -Recurse -Filter *.spi | Sort-Object FullName)
foreach ($f in $libFiles) {
    foreach ($m in [regex]::Matches([IO.File]::ReadAllText($f.FullName), $pattern)) { [void]$ids.Add($m.Groups[1].Value) }
}
$libCount = $ids.Count
$words = @()
if (Test-Path -LiteralPath $WordList) {
    $words = @([IO.File]::ReadAllLines($WordList) | Where-Object { $_ -match '^[\x21-\x7e]+$' })
    foreach ($w in $words) { [void]$ids.Add($w) }
}
$keyset = Join-Path $OutDir 'keyset.lst'
[IO.File]::WriteAllText($keyset, (($ids | Sort-Object -CaseSensitive) -join "`n") + "`n")
"keyset-source`tlib_files=$($libFiles.Count)`tlib_identifiers=$libCount`twordlist=$WordList`twordlist_ascii=$($words.Count)`twordlist_sha16=$(if (Test-Path -LiteralPath $WordList) { (Get-FileHash -LiteralPath $WordList).Hash.Substring(0, 16) } else { 'absent' })`tkeyset_sha16=$((Get-FileHash -LiteralPath $keyset).Hash.Substring(0, 16))"
Push-Location $PSScriptRoot
try {
    $build = @(& cargo build --release --offline 2>&1 | ForEach-Object { "$_" })
    if ($LASTEXITCODE -ne 0) { $build = @(& cargo build --release 2>&1 | ForEach-Object { "$_" }) }
    if ($LASTEXITCODE -ne 0) { $build | Select-Object -Last 8; exit 3 }
} finally { Pop-Location }
$exe = Join-Path $PSScriptRoot 'target/release/zerotrie-baseline'
if ($IsWindows) { $exe += '.exe' }
"toolchain`t$(& rustc --version)`tzerotrie=0.2.5"
if (Test-Path -LiteralPath '/proc/loadavg') { "load-before`t$((Get-Content '/proc/loadavg').Trim())" }
if ($Cpu -ge 0 -and (Get-Command taskset -ErrorAction Ignore)) { "pinned`tcpu=$Cpu"; & taskset -c "$Cpu" $exe $keyset $OutDir $Samples }
else { & $exe $keyset $OutDir $Samples }
$rc = $LASTEXITCODE
if (Test-Path -LiteralPath '/proc/loadavg') { "load-after`t$((Get-Content '/proc/loadavg').Trim())" }
exit $rc
