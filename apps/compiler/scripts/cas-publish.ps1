param(
    [Parameter(Mandatory)][string]$Cache,
    [string]$Oort = '/root/remote-stage/oort.sh',
    [string]$Holds,
    [string]$Stage = '/root/remote-stage/oort-stage'
)
$ErrorActionPreference = 'Stop'
$bin = Join-Path $Cache 'bin/single-flight/SpiralCompiler/Release/net11.0'
$identityPath = Join-Path $bin 'build-identity.json'
if (-not (Test-Path -LiteralPath (Join-Path $bin 'SpiralCompiler.dll')) -or -not (Test-Path -LiteralPath $identityPath)) { "cas-publish: no finished build under $bin (no SpiralCompiler.dll or build-identity.json); nothing published"; exit 3 }
$core16 = (Get-Content -Raw -LiteralPath $identityPath | ConvertFrom-Json).sourceSha16.ToLowerInvariant()
$core12 = $core16.Substring(0, 12)
if (-not $Holds) { $Holds = Join-Path ($env:LOCALAPPDATA ?? (Join-Path $HOME '.cache')) 'spiral-bin/core-holds.spi' }
if (Test-Path -LiteralPath $Holds) {
    $held = @([regex]::Matches((Get-Content -Raw -LiteralPath $Holds), 'CoreHold \("([0-9a-f]{16})", "([^"]*)"') | ForEach-Object { [pscustomobject]@{ Core = $_.Groups[1].Value; Item = $_.Groups[2].Value } })
    $rows = ([regex]::Matches((Get-Content -Raw -LiteralPath $Holds), 'CoreHold\s*\(')).Count
    if ($rows -ne $held.Count) { "cas-publish: REFUSED $Holds has $rows CoreHold row(s) but $($held.Count) parse as CoreHold (""<16 lowercase hex>"", ""<item>"", ...): the record shape changed (a stability-contract surface), so a held core could pass unseen; fix the reader before publishing"; exit 9 }
    $hit = @($held | Where-Object { $_.Core.StartsWith($core12) })
    if ($hit.Count) { "cas-publish: REFUSED core $core16 is held by $($hit[0].Item) ($Holds); install its successor instead"; exit 5 }
    "holds: $($held.Count) row(s) in $Holds, none matches $core16"
}
else { "holds: no $Holds on this machine, so no core is held here" }
$index = "backups/cas/compiler/index/spiral-bin-single-flight-$core12"
$listed = bash -c "'$Oort' lsf ':s3:oort-cas/$index' 2>/dev/null"
if ($listed) { "cas-publish: $core16 already indexed at $index; nothing to do"; exit 0 }
New-Item -ItemType Directory -Force $Stage | Out-Null
$work = Join-Path $Stage "pub-$core12-$PID"
New-Item -ItemType Directory -Force $work | Out-Null
try {
    bash -c "tar --sort=name --mtime='2026-01-01' --owner=0 --group=0 --numeric-owner -C '$bin' -cf - . | gzip -n > '$work/bin.tgz'"
    if ($LASTEXITCODE) { "cas-publish: tar failed ($LASTEXITCODE)"; exit 6 }
    $sha = (Get-FileHash -LiteralPath "$work/bin.tgz" -Algorithm SHA256).Hash.ToLowerInvariant()
    $bytes = (Get-Item -LiteralPath "$work/bin.tgz").Length
    [IO.File]::WriteAllText("$work/index", "$sha`n")
    bash -c "'$Oort' copyto '$work/bin.tgz' ':s3:oort-cas/backups/cas/compiler/$sha.tar.gz' 2>/dev/null && '$Oort' copyto '$work/index' ':s3:oort-cas/$index' 2>/dev/null"
    if ($LASTEXITCODE) { "cas-publish: upload failed ($LASTEXITCODE)"; exit 7 }
    $readIndex = (bash -c "'$Oort' cat ':s3:oort-cas/$index' 2>/dev/null").Trim()
    $readSha = (bash -c "'$Oort' cat ':s3:oort-cas/backups/cas/compiler/$sha.tar.gz' 2>/dev/null | sha256sum | cut -c1-64").Trim()
    if ($readIndex -ne $sha -or $readSha -ne $sha) { "cas-publish: READBACK-MISMATCH index '$readIndex' object '$readSha' want $sha"; exit 8 }
    "cas-publish: $core16 -> $sha bytes=$bytes index $index READBACK-OK"
}
finally { Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue }
