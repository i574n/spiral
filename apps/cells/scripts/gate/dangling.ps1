param([Parameter(Mandatory)] [string] $Before, [string] $Now = (Resolve-Path "$PSScriptRoot/../../spi").Path)
$head = '(?m)^(?:& )?(?::&? ?)?:(?:~|=|==|\||!)\s+(?:\^ )?([A-Za-z_][A-Za-z0-9_'']*)'
function Defs($text) { $s = [Collections.Generic.HashSet[string]]::new(); foreach ($m in [regex]::Matches($text, $head)) { $null = $s.Add($m.Groups[1].Value) }; , $s }
$nowText = @{}; $nowDefs = @{}; $gone = @{}
Get-ChildItem $Now -Filter *.spi | ForEach-Object { $nowText[$_.BaseName] = [IO.File]::ReadAllText($_.FullName).Replace("`r`n", "`n"); $nowDefs[$_.BaseName] = Defs $nowText[$_.BaseName] }
Get-ChildItem $Before -Filter *.spi | ForEach-Object {
    $m = $_.BaseName; $old = Defs ([IO.File]::ReadAllText($_.FullName).Replace("`r`n", "`n"))
    $left = @($nowDefs[$m] | Where-Object { $_ })
    $gone[$m] = @($old | Where-Object { $left -cnotcontains $_ })
}
$n = 0
foreach ($m in $nowText.Keys | Sort-Object) {
    $lines = $nowText[$m] -split "`n"
    $own = if ($gone.ContainsKey($m)) { $gone[$m] } else { @() }
    for ($i = 0; $i -lt $lines.Count; $i++) {
        $l = [regex]::Replace($lines[$i], '"(?:[^"\\]|\\.)*"', '""')
        foreach ($q in [regex]::Matches($l, '\b([a-z_]+)::([A-Za-z_][A-Za-z0-9_'']*)')) {
            $qm = $q.Groups[1].Value; $qn = $q.Groups[2].Value
            if ($gone.ContainsKey($qm) -and $gone[$qm] -ccontains $qn) { "${m}:$($i + 1) $qm::$qn"; $n++ }
        }
        foreach ($w in [regex]::Matches($l, "(?<![:.A-Za-z0-9_'])([a-z_][A-Za-z0-9_']*)(?=\s+[\(`"A-Za-z0-9\[]|\s*\))")) {
            $name = $w.Groups[1].Value
            if ($own -ccontains $name -and $nowText[$m] -notmatch "(?m)(:= ~?$name\b|[\(\\] ?$name :|, $name = |$name, [a-z_]+ =|\b$name =>|:: $name\b|\b$name ::|[(,] $name[,)])") { "${m}:$($i + 1) $name"; $n++ }
        }
    }
}
"dangling names: $n"
