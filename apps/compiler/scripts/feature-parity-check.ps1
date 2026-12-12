param(
    [Parameter(Mandatory)] [string] $Run
)
$ErrorActionPreference = 'Stop'
$results = Join-Path $Run 'results.tsv'
$logs = @(Get-ChildItem $Run -Filter 'worker*.log' -File)
if (-not ((Test-Path $results) -or (Test-Path (Join-Path $Run 'results.spi'))) -or -not $logs) { "feature-parity-check NOT-RUN: $Run needs results.tsv and worker*.log"; exit 75 }
$warning = [regex] 'samples/(?<sample>[^/:]+)/main\.spi:\d+:\d+: WFEAT-Unsupported: (?<feature>\w+) is not supported on the (?<backend>.+?) backend'
$claims = @{}
$raw = 0; $parsed = 0
foreach ($log in $logs) {
    $text = [IO.File]::ReadAllText($log.FullName)
    $raw += [regex]::Matches($text, 'WFEAT-Unsupported').Count
    foreach ($m in $warning.Matches($text)) {
        $parsed++
        $claims["$($m.Groups['sample'].Value)`t$($m.Groups['feature'].Value)`t$($m.Groups['backend'].Value)"] = $true
    }
}
if ($raw -ne $parsed) { "feature-parity-check NOT-RUN: $raw WFEAT lines, $parsed parsed; the warning text changed"; exit 75 }
. (Join-Path $PSScriptRoot 'results-path.ps1')
$rows = @{}
foreach ($r in Import-RunResults $Run) { $rows["$($r.id.Split('/')[-1])`t$($r.backend)"] = $r }
$wrong = [Collections.Generic.List[string]]::new()
$missing = 0; $consistent = 0
foreach ($key in ($claims.Keys | Sort-Object)) {
    $sample, $feature, $backend = $key.Split("`t")
    $row = $rows["$sample`t$backend"]
    if (-not $row) { $missing++; continue }
    if ($row.compile -eq 'ok' -and $row.native -eq 'ran' -and $row.oracle -eq 'agree') {
        $wrong.Add("the table says $feature is unsupported on $backend, but samples/$sample compiles, runs and agrees with the oracle there")
    }
    else { $consistent++ }
}
$wrong
"feature-parity-check claims=$($claims.Count) consistent=$consistent no-row=$missing contradicted=$($wrong.Count)"
if ($wrong.Count) { exit 1 }
