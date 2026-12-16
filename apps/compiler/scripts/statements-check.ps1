param([Parameter(Mandatory)] [string] $Results, [string] $Statements = '', [string] $Linked = '', [string] $Matrix = '')
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'results-path.ps1')
$bundle = Split-Path $PSScriptRoot
if (-not $Statements) { $Statements = Join-Path $bundle 'statements.spi' }
if (-not $Matrix) { $Matrix = Join-Path $bundle 'tests/matrix.psd1' }
$text = [IO.File]::ReadAllText($Statements)
$rows = @([regex]::Matches($text, '\{\s*subject = "([^"]+)";?\s*promise = (Refuses|Compiles|Warns|StaysQuiet)(?: "((?:[^"\\]|\\.)*)")?') | ForEach-Object { [pscustomobject]@{ Subject = $_.Groups[1].Value; Promise = $_.Groups[2].Value; Text = $_.Groups[3].Value } })
$refusalPromises = @{}; foreach ($r in $rows | Where-Object { $_.Subject -like 'refusal/*' }) { $refusalPromises[$r.Subject] = $r.Promise }
$byCase = @{}
foreach ($r in ((Read-SpiralSuiteRows $Results 'refusal') | Where-Object { $_.stage -in 'infer(--check)', 'parteval(--backend Rust)' })) {
    $key = "refusal/$($r.set)/$($r.case)"
    if (-not $byCase.ContainsKey($key)) { $byCase[$key] = [Collections.Generic.List[int]]::new() }
    $byCase[$key].Add([int]$r.rc)
}
$noCheck = @($refusalPromises.Keys | Where-Object { -not $byCase.ContainsKey($_) } | Sort-Object)
$noStatement = @($byCase.Keys | Where-Object { -not $refusalPromises.ContainsKey($_) } | Sort-Object)
$contradicted = @(foreach ($k in $refusalPromises.Keys | Where-Object { $byCase.ContainsKey($_) } | Sort-Object) {
    $refused = @($byCase[$k] | Where-Object { $_ -ne 0 }).Count -gt 0
    if (($refusalPromises[$k] -eq 'Refuses') -ne $refused) { "$k promises $($refusalPromises[$k]), rc $(@($byCase[$k]) -join '/')" }
})
$warnRows = @($rows | Where-Object { $_.Promise -in 'Warns', 'StaysQuiet' })
"=== statements $($rows.Count) (refusal $($refusalPromises.Count), warning $($warnRows.Count)); refusal cases in the run $($byCase.Count)"
if ($Linked) {
    $specs = (Import-PowerShellDataFile $Matrix -SkipLimitCheck).Linked
    $runs = @{}
    foreach ($r in (Read-SpiralSuiteRows $Linked 'linked')) {
        if (-not $runs.ContainsKey($r.id)) { $runs[$r.id] = [Collections.Generic.List[object]]::new() }
        $runs[$r.id].Add($r)
    }
    $stated = @{}; foreach ($w in $warnRows) { $stated[$w.Subject] = $w }
    foreach ($w in $warnRows) {
        $spec = $specs[$w.Subject]
        $key = $(if ($w.Promise -eq 'Warns') { 'Warns' } else { 'NoWarns' })
        if (-not $runs.ContainsKey($w.Subject)) { $noCheck += $w.Subject; continue }
        $failed = @($runs[$w.Subject] | Where-Object { $_.verdict -ne 'pass' })
        $asserted = $(if ($spec) { [string]$spec[$key] } else { '' })
        if ($asserted -ne $w.Text) { $contradicted += '{0} promises {1} "{2}", but the linked suite asserts {3} "{4}"' -f $w.Subject, $w.Promise, $w.Text, $key, $asserted }
        elseif ($failed.Count) {
            $why = @($failed | ForEach-Object { '{0} {1}: {2}' -f $_.backend, $_.verdict, $_.detail }) -join '; '
            $contradicted += '{0} promises {1} "{2}", linked {3}' -f $w.Subject, $w.Promise, $w.Text, $why
        }
    }
    foreach ($id in $runs.Keys | Sort-Object) {
        $spec = $specs[$id]
        if ($spec -and ($spec['Warns'] -or $spec['NoWarns']) -and -not $stated.ContainsKey($id)) {
            $kind = $(if ($spec['Warns']) { 'Warns' } else { 'NoWarns' })
            $noStatement += '{0} asserts {1} "{2}"' -f $id, $kind, $spec[$kind]
        }
    }
    "=== linked cases in the run $($runs.Count); warning statements checked $(@($warnRows | Where-Object { $runs.ContainsKey($_.Subject) }).Count) of $($warnRows.Count)"
}
"=== statements without a check: $($noCheck.Count)"; $noCheck | ForEach-Object { "    $_" }
"=== checks without a statement: $($noStatement.Count)"; $noStatement | ForEach-Object { if ($byCase.ContainsKey($_)) { "    $_ rc $(@($byCase[$_]) -join '/')" } else { "    $_" } }
"=== statements their check contradicts: $($contradicted.Count)"; $contradicted | ForEach-Object { "    $_" }
$ok = $noCheck.Count -eq 0 -and $contradicted.Count -eq 0
"VERDICT statements-check: $(if ($ok -and $noStatement.Count -eq 0) { 'GREEN' } elseif ($ok) { 'AMBER (checks without a statement)' } else { 'RED' })$(if (-not $Linked) { ' (refusal statements only; pass -Linked to check the warning statements)' })"
exit $(if ($ok) { 0 } else { 1 })
