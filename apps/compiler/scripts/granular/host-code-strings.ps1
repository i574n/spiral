param([string] $Root = '', [string] $Out = '', [string[]] $Files = @(), [int] $MinLines = 3, [int] $MinMarks = 2)
$ErrorActionPreference = 'Stop'
if (-not $Root) { $Root = (Resolve-Path (Join-Path $PSScriptRoot '../../../../..')).Path }
$Root = $Root -replace '\\', '/'
$skip = '(^|/)(\.cache|drafts|release-tree|\.land-base|out|remote-stage|bin|obj|target|node_modules|\.git)/|^The-Spiral-Language/|^archive/|^i574n\.github/docs/backlog/state/|/deps/The-Spiral-Language/'
if (-not $Files.Count) {
    $rg = Get-Command rg -ErrorAction SilentlyContinue
    $all = if ($rg) { @(& $rg.Source --files -g '*.spi' $Root 2>$null) } else { @(Get-ChildItem $Root -Recurse -File -Filter *.spi -ErrorAction SilentlyContinue | ForEach-Object FullName) }
    $Files = @($all | ForEach-Object { ($_ -replace '\\', '/').Substring($Root.TrimEnd('/').Length + 1) } | Where-Object { $_ -notmatch $skip } | Sort-Object)
}
$code = [regex] '(;\s*$|[{}]|\bfn\b|\bdef\b|\blet\b|\bfor\b|\bwhile\b|\breturn\b|\bmatch\b|\bimpl\b|\bfunction\b|\bparam\(|\$\(|\becho\b|=>|->)'
$flow = [regex] '\b(for|while|loop|match|if|else|elif|foreach|switch|case|try|catch)\b'
$stmt = [regex] '(?m);\s*$'
$implFor = [regex] '\bimpl\b[^{\n]*?\bfor\b'
$rows = [Collections.Generic.List[object]]::new()
$scanned = 0
foreach ($rel in $Files) {
    $t = [IO.File]::ReadAllText((Join-Path $Root $rel))
    $scanned++
    if ($t.IndexOf('"""') -lt 0 -and $t.IndexOf("`$'") -lt 0) { continue }
    $n = $t.Length; $i = 0; $line = 1
    while ($i -lt $n) {
        $c = $t[$i]
        if ($c -eq "`n") { $line++; $i++; continue }
        if ($c -eq '/' -and $i + 1 -lt $n -and $t[$i + 1] -eq '/') { while ($i -lt $n -and $t[$i] -ne "`n") { $i++ }; continue }
        $kind = $null; $body = $null
        if ($c -eq '"' -and $i + 2 -lt $n -and $t[$i + 1] -eq '"' -and $t[$i + 2] -eq '"') {
            $end = $t.IndexOf('"""', $i + 3); if ($end -lt 0) { break }
            $kind = 'triple'; $body = $t.Substring($i + 3, $end - $i - 3); $i = $end + 3
        } elseif ($c -eq '$' -and $i + 1 -lt $n -and $t[$i + 1] -eq "'") {
            $j = $i + 2; while ($j -lt $n -and $t[$j] -ne "'") { if ($t[$j] -eq '\') { $j++ } elseif ($t[$j] -eq '{' -and $j + 1 -lt $n -and $t[$j + 1] -eq '!') { $close = $t.IndexOf('}', $j); if ($close -gt 0) { $j = $close } }; $j++ }
            $kind = 'macro'; $body = $t.Substring($i + 2, [Math]::Max(0, $j - $i - 2)); $i = $j + 1
        } elseif ($c -eq '"') {
            $j = $i + 1; while ($j -lt $n -and $t[$j] -ne '"') { if ($t[$j] -eq '\') { $j++ }; $j++ }
            $kind = 'plain'; $body = $t.Substring($i + 1, [Math]::Max(0, [Math]::Min($j, $n) - $i - 1)); $i = $j + 1
        } elseif ($c -eq "'" -and $i + 2 -lt $n -and $t[$i + 2] -eq "'") { $i += 3; continue }
        else { $i++; continue }
        $spans = $body.Split("`n").Count
        $start = $line
        $line += $spans - 1
        if ($spans -ge $MinLines) {
            $marks = $code.Matches($body).Count
            if ($marks -ge $MinMarks) {
                $control = $flow.Matches($implFor.Replace($body, 'impl')).Count
                $statements = $stmt.Matches($body).Count
                $rows.Add([pscustomobject]@{ File = $rel; Line = $start; Kind = $kind; Lines = $spans; Control = $control; Statements = $statements; Logic = ($control -gt 0 -or $statements -ge 3) })
            }
        }
    }
}
if ($Out) { [IO.File]::WriteAllLines($Out, [string[]]@($rows | ForEach-Object { "$($_.File)`t$($_.Line)`t$($_.Kind)`t$($_.Lines)`t$($_.Control)`t$($_.Statements)`t$(if ($_.Logic) { 'logic' } else { 'primitive' })" })) }
$logic = @($rows | Where-Object Logic)
"SCANNED $scanned .spi files under $Root; $($rows.Count) multi-line host-code strings ($(($rows | Measure-Object Lines -Sum).Sum + 0) lines): LOGIC $($logic.Count) ($(($logic | Measure-Object Lines -Sum).Sum + 0) lines, control flow or 3+ statements), boundary primitives $($rows.Count - $logic.Count)"
if (-not $scanned) { throw 'host-code-strings: no .spi file scanned, so no verdict' }
$rows | Group-Object { ($_.File -split '/')[0..1] -join '/' } | ForEach-Object { $l = @($_.Group | Where-Object Logic); [pscustomobject]@{ Tree = $_.Name; Sites = $_.Count; LogicSites = $l.Count; LogicLines = ($l | Measure-Object Lines -Sum).Sum + 0; Lines = ($_.Group | Measure-Object Lines -Sum).Sum; Largest = ($_.Group | Measure-Object Lines -Maximum).Maximum } } | Sort-Object LogicLines -Descending | Format-Table -AutoSize | Out-String -Width 160
