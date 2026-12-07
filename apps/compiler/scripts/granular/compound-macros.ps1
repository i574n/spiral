param([Parameter(Mandatory)][string[]]$Repo, [switch]$Count, [string]$Sites)
$ErrorActionPreference = 'Stop'
$macro = [regex]'\$''((?:[^''\\]|\\.)*)'''
$call = [regex]'(?<![A-Za-z0-9_])(?:[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*|\.[A-Za-z_][A-Za-z0-9_]*)(?:::<[^>]*>)?\('
$conversion = [regex]'\.to_string\(\)|\.to_owned\(\)|::from\(|\.into\(\)|\.as_str\(\)|\.to_vec\(\)'
$hardArg = [regex]'\(\s*(?:"[^"]*"|-?\d+(?:\.\d+)?(?:[iuf](?:8|16|32|64|size))?)\s*[,)]|,\s*(?:"[^"]*"|-?\d+(?:\.\d+)?)\s*[,)]'
$skipped = 'deps/*', 'generated/*', 'docs/backlog/*', 'apps/compiler/samples/*', 'apps/compiler/tests/*'
$rows = [Collections.Generic.List[object]]::new()
$found = [Collections.Generic.List[string]]::new()
foreach ($root in $Repo) {
    $full = (Resolve-Path -LiteralPath $root).Path
    $name = Split-Path $full -Leaf
    $files = @(git -C $full ls-files '*.spi' '*.spir' | Where-Object { $rel = $_; -not @($skipped | Where-Object { $rel -like $_ }).Count })
    $n = [ordered]@{ repo = $name; files = $files.Count; macros = 0; chain = 0; conversion_call = 0; hardcoded_arg = 0; all_three = 0; any = 0 }
    foreach ($rel in $files) {
        $path = Join-Path $full $rel
        if (-not (Test-Path -LiteralPath $path)) { continue }
        $lineNo = 0
        foreach ($line in [IO.File]::ReadLines($path)) {
            $lineNo++
            foreach ($m in $macro.Matches($line)) {
                $text = $m.Groups[1].Value
                $calls = $call.Matches($text).Count
                if ($calls -eq 0) { continue }
                $n.macros++
                $kinds = @()
                if ($calls -ge 2) { $n.chain++; $kinds += 'chain' }
                if ($conversion.IsMatch($text) -and ($calls -ge 2 -or -not $conversion.IsMatch($text.Trim()))) { $n.conversion_call++; $kinds += 'conversion-call' }
                if ($hardArg.IsMatch($text)) { $n.hardcoded_arg++; $kinds += 'hardcoded-arg' }
                if ($kinds.Count -eq 3) { $n.all_three++ }
                if ($kinds.Count -gt 0) { $n.any++; $found.Add("$name/${rel}:$lineNo`t$($kinds -join ',')`t$calls`t$($text.Substring(0, [Math]::Min(160, $text.Length)))") }
            }
        }
    }
    $rows.Add([pscustomobject]$n)
}
if ($Sites) { [IO.File]::WriteAllLines($Sites, [string[]]$found) }
if ($Count) { $rows | ForEach-Object { "compound-macros repo=$($_.repo) files=$($_.files) macros=$($_.macros) chain=$($_.chain) conversion_call=$($_.conversion_call) hardcoded_arg=$($_.hardcoded_arg) all_three=$($_.all_three) any=$($_.any)" } }
else { $found }
