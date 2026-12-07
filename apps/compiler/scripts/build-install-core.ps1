param([Parameter(Mandatory)] [string] $Expect, [string] $Name = '', [string] $AvoidJobPattern = 'no-train-to-wait-for')
$ErrorActionPreference = 'Stop'
$Expect = $Expect.ToUpperInvariant()
if (-not $Name) { $Name = $Expect.Substring(0, 8).ToLowerInvariant() }
$core = (Get-FileHash (Join-Path $PSScriptRoot '../spiral_compiler.fs')).Hash.Substring(0, 16)
"=== tree core $core (expect $Expect)"
if ($core -ne $Expect) { 'ABORT: the tree holds a different core'; exit 2 }
& (Join-Path $PSScriptRoot 'build-candidate.ps1') -Name $Name
if ($LASTEXITCODE) { "ABORT: candidate build exit $LASTEXITCODE"; exit 3 }
& (Join-Path $PSScriptRoot 'install-when-clear.ps1') -Name $Name -AvoidJobPattern $AvoidJobPattern
"=== install exit $LASTEXITCODE"
exit $LASTEXITCODE
