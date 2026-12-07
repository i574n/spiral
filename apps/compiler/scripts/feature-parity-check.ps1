param(
    [Parameter(Mandatory)] [string] $Run
)
$ErrorActionPreference = 'Stop'
$results = Join-Path $Run 'results.tsv'
$logs = @(Get-ChildItem $Run -Filter 'worker*.log' -File)
if (-not (Test-Path $results) -or -not $logs) { "feature-parity-check NOT-RUN: $Run needs results.tsv and worker*.log"; exit 75 }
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
$rows = @{}
$header = $null
foreach ($line in [IO.File]::ReadLines($results)) {
    $cells = $line.Split("`t")
    if (-not $header) { $header = $cells; continue }
    $rows["$($cells[0].Split('/')[-1])`t$($cells[1])"] = $cells
}
$col = @{}; for ($i = 0; $i -lt $header.Count; $i++) { $col[$header[$i]] = $i }
$wrong = [Collections.Generic.List[string]]::new()
$missing = 0; $consistent = 0
foreach ($key in ($claims.Keys | Sort-Object)) {
    $sample, $feature, $backend = $key.Split("`t")
    $row = $rows["$sample`t$backend"]
    if (-not $row) { $missing++; continue }
    if ($row[$col.compile] -eq 'ok' -and $row[$col.native] -eq 'ran' -and $row[$col.oracle] -eq 'agree') {
        $wrong.Add("the table says $feature is unsupported on $backend, but samples/$sample compiles, runs and agrees with the oracle there")
    }
    else { $consistent++ }
}
$wrong
"feature-parity-check claims=$($claims.Count) consistent=$consistent no-row=$missing contradicted=$($wrong.Count)"
if ($wrong.Count) { exit 1 }
