#requires -Version 7
param(
    [Parameter(Mandatory)] [string] $Root,
    [ValidateSet('Report', 'Check', 'Update')] [string] $Mode = 'Report',
    [string] $Baseline = '',
    [switch] $List,
    [switch] $SelfTest
)
$ErrorActionPreference = 'Stop'
$Root = (Resolve-Path -LiteralPath $Root).Path
if (-not $Baseline) {
    $home2 = if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'ps1-lint' } else { Join-Path $HOME '.local/share/ps1-lint' }
    $Baseline = Join-Path $home2 ((Split-Path $Root -Leaf) + '.json')
}
function Read-Baseline([string] $path) {
    if (-not (Test-Path -LiteralPath $path)) { return $null }
    $b = @{}
    if ($path -match '\.ps1$') { $h = & $path; foreach ($k in $h.Keys) { $b[$k] = [int]$h[$k] } }
    else { (Get-Content -LiteralPath $path -Raw | ConvertFrom-Json).PSObject.Properties | ForEach-Object { $b[$_.Name] = [int]$_.Value } }
    $b
}
function Write-Baseline([string] $path, $counts) {
    New-Item -ItemType Directory -Force (Split-Path $path -Parent) | Out-Null
    if ($path -match '\.ps1$') { $lines = @('@{') + @($counts.Keys | ForEach-Object { "    '$_' = $($counts[$_])" }) + @('}'); Set-Content -LiteralPath $path -Value $lines }
    else { $counts | ConvertTo-Json -Depth 2 | Set-Content -LiteralPath $path }
}
$rules = [ordered]@{
    'PS001-parse'          = 'the file does not parse (e.g. "$name:" in a string is a scope qualifier; a foreach statement cannot be piped)'
    'PS002-wmi'            = 'Get-CimInstance/Get-WmiObject Win32_*: seconds to minutes under load; use scripts/lib/proc-fast.ps1 (12-10, 131x)'
    'PS003-windows-ps51'   = 'powershell.exe is Windows PowerShell 5.1; the fleet runs pwsh 7 everywhere (user 12-10)'
    'PS004-alias-shadow'   = 'a function named like a built-in alias never runs: aliases resolve first (11-08: Set, R)'
    'PS005-const-assign'   = 'assigning $true/$false/$null fails and the next loop runs on the constant'
    'PS006-backup-sync'    = 'rclone sync/move onto a backup prefix deletes or overwrites good copies; use copy with --immutable or --backup-dir (user 12-10)'
    'PS007-recurse-filter' = 'Get-ChildItem -Recurse piped into a path filter walks everything first; prune inside the walk (12-10: 57k Temp folders, 2 h 40 min)'
    'PS008-nonewline-join' = 'Set-Content -NoNewline on piped lines joins them into one line'
    'PS009-machine-name'   = 'a private machine name in repo code; route through Get-RoleRoute / a role (INFRA-NAMES-OUT-OF-REPOS)'
    'PS010-visible-window' = 'Start-Process without -WindowStyle Hidden or -NoNewWindow opens a visible window (user: no visible windows)'
    'PS011-dotnet-relpath' = '.NET IO with a relative path resolves against the process cwd, not Set-Location (11-09: stray empty files)'
    'PS012-schtask-erroraction' = 'ScheduledTask cmdlets ignore $ErrorActionPreference; pass -ErrorAction Stop'
    'PS013-catch-dollar-underscore' = 'inside catch in a pipeline block, $_ is the error record, not the item (11-12: a fallback moved the wrong file; 4 lanes)'
    'PS014-encoding-default' = '[Text.Encoding]::Default is UTF-8 in pwsh 7, not cp1252 (11-27: accented Delphi paths became ??????)'
    'PS015-psi-array' = 'ProcessStartInfo::new($exe, @(...)) binds the single-string overload and splits on spaces (12-09: "Banco de Dados")'
    'PS016-json-no-depth' = 'ConvertTo-Json defaults to -Depth 2 and silently flattens nested objects (12-10/11: decision cards, fleet roles)'
    'PS017-substring-literal' = '.Substring(0, <literal>) throws on shorter text and hides the real result (several lanes, 12-10)'
    'PS018-comma-plus' = '"," binds tighter than "+": @(a + "x", b) is not a pair (12-10/11: replacement pairs, elder3 3x)'
    'PS019-exitcode-after-cut' = '$LASTEXITCODE read right after a native pipeline cut with Select-Object -First/-Last (12-08: exit 0 beside clippy errors)'
    'PS020-git-diff-capture' = 'git diff/show piped into Set-Content/Out-File drops or adds CR bytes; use git diff --output (11-22, 12-11: patches that do not apply)'
    'PS021-advanced-forwarder' = 'a [Parameter]/[CmdletBinding] param block makes common parameters steal the forwarded @args (-Out -> -OutVariable, 12-0x)'
    'PS022-start-job' = 'Start-Job dies with the short-lived shell that started it (12-10: a release launched from a tool shell vanished)'
    'PS023-psd1-no-skiplimit' = 'Import-PowerShellDataFile throws on large data files without -SkipLimitCheck (12-10: backup ledger silent for days)'
    'PS024-dotsourced-toplevel-loop' = 'a top-level loop in a dot-sourced lib overwrites the caller''s variables (12-07: connect.ps1 broken 4 min)'
    'PS026-param-case-shadow' = 'a function parameter that differs from a script parameter only by case is the SAME variable inside the function (12-11: catalog prefix doubled, "$Prefix/$prefix")'
    'PS027-crlf-anchor' = 'a multi-line anchor (here-string or backtick-n) matched against file text that is never CRLF-normalized matches nothing on CRLF files (12-10: shape differs, patches that did not apply)'
    'PS028-last-line-verdict' = 'success judged from the last line of a tool''s output; tools print warnings after their ok line (12-10: 35 tag writes counted as failures, a refused set looked fine)'
    'PS025-bare-tar-drive' = 'bare tar may resolve to GNU tar, which reads C: as a remote host (12-10: every port "did not apply")'
}
$aliases = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase); foreach ($a in Get-Alias) { $null = $aliases.Add($a.Name) }
$machineWords = @()
$cfgPath = Join-Path $HOME '.rig/node-tunnels/fleet-config.json'
if (Test-Path -LiteralPath $cfgPath) {
    $cfg = Get-Content -LiteralPath $cfgPath -Raw | ConvertFrom-Json
    $machineWords = @(@($cfg.machines) + @($cfg.hosts.PSObject.Properties | ForEach-Object { $_.Name; $_.Value }) | Where-Object { $_ -and $_.Length -ge 4 } | ForEach-Object { $_.ToLower() } | Sort-Object -Unique)
}
$commonWords = @('alias', 'node', 'hub', 'store', 'compute', 'work', 'home')
$machineRx = if ($machineWords.Count) { [regex]('(?i)(?<![A-Za-z0-9_-])(' + (($machineWords | ForEach-Object { [regex]::Escape($_) }) -join '|') + ')(?![A-Za-z0-9_])') } else { $null }

$findings = [Collections.Generic.List[object]]::new()
function Add-Finding([string] $file, [int] $line, [string] $rule, [string] $text) { $findings.Add([pscustomobject]@{ File = $file; Line = $line; Rule = $rule; Text = $text }) }
function Get-Arg([Management.Automation.Language.CommandAst] $c) { @($c.CommandElements | Select-Object -Skip 1 | ForEach-Object { $_.Extent.Text }) }

$prune = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase); foreach ($d in '.git', 'node_modules', 'target', 'archive', '.cache', 'drafts', 'obj', '_build', 'deps', '.venv') { $null = $prune.Add($d) }; if (-not $SelfTest) { $null = $prune.Add('lint-fixtures') }
$found = [Collections.Generic.List[IO.FileInfo]]::new(); $stack = [Collections.Generic.Stack[string]]::new(); $stack.Push($Root)
while ($stack.Count) {
    $dir = $stack.Pop()
    try { foreach ($f in [IO.Directory]::EnumerateFiles($dir)) { if ($f -match '(?i)\.ps(m)?1$') { $found.Add([IO.FileInfo]::new($f)) } } } catch { continue }
    try { foreach ($sub in [IO.Directory]::EnumerateDirectories($dir)) { $di = [IO.DirectoryInfo]::new($sub); if (-not $prune.Contains($di.Name) -and -not ($di.Attributes -band [IO.FileAttributes]::ReparsePoint)) { $stack.Push($sub) } } } catch { }
}
$files = $found
foreach ($f in $files) {
    $rel = [IO.Path]::GetRelativePath($Root, $f.FullName) -replace '\\', '/'
    $errs = $null; $tokens = $null
    $ast = [Management.Automation.Language.Parser]::ParseFile($f.FullName, [ref]$tokens, [ref]$errs)
    if ($errs.Count) { Add-Finding $rel $errs[0].Extent.StartLineNumber 'PS001-parse' $errs[0].Message; continue }
    foreach ($c in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.CommandAst] }, $true)) {
        $name = $c.GetCommandName(); $args2 = Get-Arg $c; $line = $c.Extent.StartLineNumber; $joined = $args2 -join ' '
        $inFallback = $false; $up = $c.Parent; while ($up) { if ($up -is [Management.Automation.Language.FunctionDefinitionAst] -and $up.Name -like 'Get-Fast*') { $inFallback = $true; break }; $up = $up.Parent }
        if ($name -in 'Get-CimInstance', 'Get-WmiObject', 'gwmi' -and $joined -match '\bWin32_\w+' -and -not $inFallback) { Add-Finding $rel $line 'PS002-wmi' $c.Extent.Text }
        if ($name -match '^(powershell|powershell\.exe)$' -or ($name -eq 'Start-Process' -and $joined -match '(?i)\bpowershell(\.exe)?\b')) { Add-Finding $rel $line 'PS003-windows-ps51' $c.Extent.Text }
        if ($name -match '(?i)^rclone(\.exe)?$' -and $args2.Count -and $args2[0] -match '^(sync|move|moveto)$' -and $joined -match 'backups/' -and $joined -notmatch '--backup-dir') { Add-Finding $rel $line 'PS006-backup-sync' $c.Extent.Text }
        if ($name -eq 'Set-Content' -and $joined -match '-NoNewline' -and $c.Parent -is [Management.Automation.Language.PipelineAst] -and $c.Parent.PipelineElements.Count -gt 1) { Add-Finding $rel $line 'PS008-nonewline-join' $c.Extent.Text }
        if ($name -eq 'Start-Process' -and $joined -notmatch '-WindowStyle\s+Hidden|-NoNewWindow') { Add-Finding $rel $line 'PS010-visible-window' $c.Extent.Text }
        if ($name -match '^(Register|Set|Unregister|Start|Stop|Enable|Disable)-ScheduledTask$' -and $joined -notmatch '-ErrorAction\s+(Stop|SilentlyContinue|Ignore)|-EA\s') { Add-Finding $rel $line 'PS012-schtask-erroraction' $c.Extent.Text }
    }
    foreach ($p in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.PipelineAst] }, $true)) {
        $els = @($p.PipelineElements)
        if ($els.Count -ge 2 -and $els[0] -is [Management.Automation.Language.CommandAst] -and $els[0].GetCommandName() -in 'Get-ChildItem', 'gci', 'dir', 'ls' -and ((Get-Arg $els[0]) -join ' ') -match '-Recurse' -and $els[1].Extent.Text -match '(?i)^(Where-Object|where|\?)\b.*(FullName|DirectoryName|\.Path)\b.*-(not)?(match|like)') { Add-Finding $rel $p.Extent.StartLineNumber 'PS007-recurse-filter' $p.Extent.Text }
    }
    foreach ($fd in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] }, $true)) { if ($aliases.Contains($fd.Name)) { Add-Finding $rel $fd.Extent.StartLineNumber 'PS004-alias-shadow' "function $($fd.Name)" } }
    foreach ($as in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.AssignmentStatementAst] }, $true)) { if ($as.Left.Extent.Text -match '^\$(true|false)$') { Add-Finding $rel $as.Extent.StartLineNumber 'PS005-const-assign' $as.Extent.Text } }
    foreach ($ie in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.InvokeMemberExpressionAst] -and $n.Static -and $n.Expression.Extent.Text -match '(?i)^\[(System\.)?IO\.(File|Directory)\]$' }, $true)) {
        $first = @($ie.Arguments)[0]
        if ($first -is [Management.Automation.Language.StringConstantExpressionAst] -and $first.Value -notmatch '^([A-Za-z]:[\\/]|[\\/]|~)') { Add-Finding $rel $ie.Extent.StartLineNumber 'PS011-dotnet-relpath' $ie.Extent.Text }
    }
    $A = 'System.Management.Automation.Language'
    $okErr = 'Exception', 'ScriptStackTrace', 'InvocationInfo', 'ErrorDetails', 'CategoryInfo', 'FullyQualifiedErrorId', 'TargetObject', 'ToString'
    foreach ($cc in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.CatchClauseAst] }, $true)) {
        $inPipe = $false; $up = $cc.Parent; while ($up) { if ($up -is [Management.Automation.Language.ScriptBlockExpressionAst] -and $up.Parent -is [Management.Automation.Language.CommandAst] -and $up.Parent.GetCommandName() -in 'ForEach-Object', '%', 'Where-Object', '?', 'foreach', 'where') { $inPipe = $true; break }; if ($up -is [Management.Automation.Language.FunctionDefinitionAst]) { break }; $up = $up.Parent }
        if (-not $inPipe) { continue }
        foreach ($me in $cc.Body.FindAll({ param($n) $n -is [Management.Automation.Language.MemberExpressionAst] -and $n.Expression -is [Management.Automation.Language.VariableExpressionAst] -and $n.Expression.VariablePath.UserPath -eq '_' }, $true)) { if ("$($me.Member)" -notin $okErr) { Add-Finding $rel $me.Extent.StartLineNumber 'PS013-catch-dollar-underscore' $me.Extent.Text } }
    }
    foreach ($tx in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.MemberExpressionAst] -and $n.Static -and $n.Expression.Extent.Text -match '(?i)^\[(System\.)?Text\.Encoding\]$' -and "$($n.Member)" -eq 'Default' }, $true)) { Add-Finding $rel $tx.Extent.StartLineNumber 'PS014-encoding-default' $tx.Extent.Text }
    foreach ($ie in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.InvokeMemberExpressionAst] }, $true)) {
        $argsL = @($ie.Arguments); $mem = "$($ie.Member)"
        if ($ie.Static -and $mem -eq 'new' -and $ie.Expression.Extent.Text -match '(?i)ProcessStartInfo\]$' -and $argsL.Count -eq 2 -and ($argsL[1] -is [Management.Automation.Language.ArrayExpressionAst] -or $argsL[1] -is [Management.Automation.Language.ArrayLiteralAst])) { Add-Finding $rel $ie.Extent.StartLineNumber 'PS015-psi-array' $ie.Extent.Text }
        if ($mem -eq 'Substring' -and $argsL.Count -eq 2 -and $argsL[1] -is [Management.Automation.Language.ConstantExpressionAst] -and $ie.Expression.Extent.Text -notmatch '(?i)(sha|hash|stamp|guid|basename|\$ts\b|\$id\b|\.id\b|want|\$head\b)') { Add-Finding $rel $ie.Extent.StartLineNumber 'PS017-substring-literal' $ie.Extent.Text }
    }
    foreach ($be in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.BinaryExpressionAst] -and $n.Operator -eq 'Plus' -and $n.Right -is [Management.Automation.Language.ArrayLiteralAst] }, $true)) { Add-Finding $rel $be.Extent.StartLineNumber 'PS018-comma-plus' $be.Extent.Text }
    foreach ($c in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.CommandAst] }, $true)) {
        $name = $c.GetCommandName(); $joined = (Get-Arg $c) -join ' '; $line = $c.Extent.StartLineNumber
        if ($name -eq 'ConvertTo-Json' -and $joined -notmatch '(?i)-Depth\b') { Add-Finding $rel $line 'PS016-json-no-depth' $c.Extent.Text }
        if ($name -eq 'Start-Job') { Add-Finding $rel $line 'PS022-start-job' $c.Extent.Text }
        if ($name -eq 'Import-PowerShellDataFile' -and $joined -notmatch '(?i)-SkipLimitCheck') { Add-Finding $rel $line 'PS023-psd1-no-skiplimit' $c.Extent.Text }
        if ($name -eq 'tar' -and $joined -match '(^|\s|["''])[A-Za-z]:[\\/]') { Add-Finding $rel $line 'PS025-bare-tar-drive' $c.Extent.Text }
    }
    foreach ($p in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.PipelineAst] }, $true)) {
        $els = @($p.PipelineElements); if ($els.Count -lt 2 -or $els[0] -isnot [Management.Automation.Language.CommandAst]) { continue }
        $g = $els[0]; $ga = Get-Arg $g
        if ($g.GetCommandName() -eq 'git' -and @($ga | Where-Object { $_ -in 'diff', 'format-patch', 'show' }).Count -and @($els | Select-Object -Skip 1 | Where-Object { $_ -is [Management.Automation.Language.CommandAst] -and $_.GetCommandName() -in 'Set-Content', 'Out-File', 'Add-Content' }).Count) { Add-Finding $rel $p.Extent.StartLineNumber 'PS020-git-diff-capture' $p.Extent.Text }
    }
    foreach ($sb in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.NamedBlockAst] -or $n -is [Management.Automation.Language.StatementBlockAst] }, $true)) {
        $st = @($sb.Statements)
        for ($k = 0; $k -lt $st.Count - 1; $k++) {
            $pl = $st[$k]; if ($pl -isnot [Management.Automation.Language.PipelineAst]) { continue }
            $els = @($pl.PipelineElements); if ($els.Count -lt 2) { continue }
            $first = $els[0]; $last = $els[-1]
            $native = $first -is [Management.Automation.Language.CommandAst] -and ($first.InvocationOperator -ne 'Unknown' -or ($first.GetCommandName() -and $first.GetCommandName() -notmatch '^\w+-\w+$'))
            if ($native -and $last -is [Management.Automation.Language.CommandAst] -and $last.GetCommandName() -in 'Select-Object', 'select' -and ((Get-Arg $last) -join ' ') -match '(?i)-(First|Last)\b' -and $st[$k + 1].Extent.Text -match '\$LASTEXITCODE') { Add-Finding $rel $st[$k + 1].Extent.StartLineNumber 'PS019-exitcode-after-cut' $st[$k + 1].Extent.Text }
        }
    }
    if ($ast.ParamBlock -and $ast.FindAll({ param($n) $n -is [Management.Automation.Language.VariableExpressionAst] -and $n.Splatted -and $n.VariablePath.UserPath -eq 'args' }, $true).Count) {
        $adv = @($ast.ParamBlock.Attributes | Where-Object { $_.TypeName.Name -eq 'CmdletBinding' }).Count + @($ast.ParamBlock.Parameters | ForEach-Object { $_.Attributes } | Where-Object { $_.TypeName.Name -eq 'Parameter' }).Count
        if ($adv) { Add-Finding $rel $ast.ParamBlock.Extent.StartLineNumber 'PS021-advanced-forwarder' 'param block with [Parameter]/[CmdletBinding] in a script that forwards @args' }
    }
    $normalizes = $ast.Extent.Text -match '(?i)Replace\(\s*"`r`n"\s*,\s*"`n"\s*\)|-replace\s+"`r`n"|-replace\s+''\\r\\n''|-replace\s+''\\r\?\\n'''
    if (-not $normalizes) {
        foreach ($ie in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.InvokeMemberExpressionAst] -and "$($n.Member)" -in 'Replace', 'Contains', 'IndexOf' }, $true)) {
            $a0 = @($ie.Arguments)[0]; if (-not $a0) { continue }
            $multi = ($a0 -is [Management.Automation.Language.StringConstantExpressionAst] -or $a0 -is [Management.Automation.Language.ExpandableStringExpressionAst]) -and ($a0.Value -match "`n" -or $a0.Extent.Text -match '`n')
            if ($multi -and $a0.Value -notmatch "^`r?`n$") { Add-Finding $rel $ie.Extent.StartLineNumber 'PS027-crlf-anchor' (($ie.Extent.Text -split "`n")[0]) }
        }
    }
    foreach ($bx in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.BinaryExpressionAst] -and "$($n.Operator)" -match '^(Imatch|Cmatch|Ilike|Clike|Ieq|Ceq)$' -and $n.Left.Extent.Text -match '(?i)Select-Object\s+-Last\b|\|\s*select\s+-Last\b' }, $true)) { Add-Finding $rel $bx.Extent.StartLineNumber 'PS028-last-line-verdict' $bx.Extent.Text }
    if ($ast.ParamBlock) {
        $scriptParams =@($ast.ParamBlock.Parameters | ForEach-Object { $_.Name.VariablePath.UserPath })
        foreach ($fd in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] }, $true)) {
            $fps = @(if ($fd.Parameters) { $fd.Parameters } elseif ($fd.Body.ParamBlock) { $fd.Body.ParamBlock.Parameters })
            foreach ($fp in $fps) { $n = $fp.Name.VariablePath.UserPath; $clash = @($scriptParams | Where-Object { $_ -ieq $n -and $_ -cne $n }); if ($clash.Count) { Add-Finding $rel $fp.Extent.StartLineNumber 'PS026-param-case-shadow' "function $($fd.Name) param `$$n shadows script param `$$($clash[0])" } }
        }
    }
    if ($rel -match '(^|/)lib/|(^|/)lib-[^/]+\.ps1$') {
        foreach ($s in @($ast.EndBlock.Statements)) { if ($s -is [Management.Automation.Language.ForEachStatementAst] -or $s -is [Management.Automation.Language.ForStatementAst]) { Add-Finding $rel $s.Extent.StartLineNumber 'PS024-dotsourced-toplevel-loop' ($s.Extent.Text -split "`n")[0] } }
    }
    if ($machineRx) {
        foreach ($s in $ast.FindAll({ param($n) $n -is [Management.Automation.Language.StringConstantExpressionAst] -or $n -is [Management.Automation.Language.ExpandableStringExpressionAst] }, $true)) {
            if ($s.Parent -is [Management.Automation.Language.CommandAst] -and @($s.Parent.CommandElements)[0] -eq $s) { continue }
            $v = if ($s -is [Management.Automation.Language.StringConstantExpressionAst]) { $s.Value } else { $s.Value }
            $m = $machineRx.Match($v)
            while ($m.Success) {
                $after = if ($m.Index + $m.Length -lt $v.Length) { $v[$m.Index + $m.Length] } else { '' }; $before = if ($m.Index -gt 0) { $v[$m.Index - 1] } else { '' }
                $realmAddress = "$after" -eq '/' -and "$before" -notin '/', '\'
                $commonWord = $m.Value.ToLower() -in $commonWords -and "$before" -notin '/', '\' -and "$after" -notin '/', '\'
                if (-not $realmAddress -and -not $commonWord) { break }
                $m = $m.NextMatch()
            }
            if ($m.Success) { Add-Finding $rel $s.Extent.StartLineNumber 'PS009-machine-name' ("'" + $m.Value + "' in " + $v.Substring(0, [Math]::Min(80, $v.Length))) }
        }
    }
}

$counts = [ordered]@{}; foreach ($r in $rules.Keys) { $counts[$r] = @($findings | Where-Object Rule -eq $r).Count }
$base = Read-Baseline $Baseline
"ps1-lint: $($files.Count) files under $Root, $($findings.Count) findings"
foreach ($r in $rules.Keys) {
    $was = if ($base -and $base.ContainsKey($r)) { $base[$r] } else { $null }
    $trend = if ($null -eq $was) { '' } elseif ($counts[$r] -gt $was) { "  ROSE from $was" } elseif ($counts[$r] -lt $was) { "  down from $was" } else { '' }
    if ($counts[$r] -or $trend) { '  {0,-26} {1,5}{2}   {3}' -f $r, $counts[$r], $trend, $rules[$r] }
}
if ($List) { $findings | Sort-Object Rule, File, Line | ForEach-Object { '  {0} {1}:{2}  {3}' -f $_.Rule, $_.File, $_.Line, ($_.Text -replace '\s+', ' ').Substring(0, [Math]::Min(120, ($_.Text -replace '\s+', ' ').Length)) } }
if ($SelfTest) {
    $miss = @()
    foreach ($fx in $files | Where-Object { $_.BaseName -match '^PS\d{3}-' }) {
        $rid = $fx.BaseName; $relFx = [IO.Path]::GetRelativePath($Root, $fx.FullName) -replace '\\', '/'
        $hit = @($findings | Where-Object { $_.Rule -eq $rid -and $_.File -eq $relFx }).Count
        '  {0} {1,-34} {2} hit(s) in its fixture' -f $(if ($hit) { 'PASS' } else { 'MISS' }), $rid, $hit
        if (-not $hit) { $miss += $rid }
    }
    if ($miss.Count) { "PS1-LINT SELFTEST FAIL: $($miss -join ', ') did not hit their fixtures"; exit 1 }
    'PS1-LINT SELFTEST PASS: every rule hits its fixture'; exit 0
}
if ($Mode -eq 'Check') {
    if (-not $base) { "PS1-LINT CHECK FAIL: no baseline at $Baseline (run -Mode Update once)"; exit 1 }
    $rose = @($rules.Keys | Where-Object { $counts[$_] -gt $(if ($base.ContainsKey($_)) { $base[$_] } else { 0 }) })
    if ($rose.Count) { "PS1-LINT CHECK FAIL: rose in $($rose -join ', ')"; exit 1 }
    'PS1-LINT CHECK PASS: no rule rose above its baseline'
}
if ($Mode -eq 'Update') {
    $new = [ordered]@{}; foreach ($r in $rules.Keys) { $new[$r] = if ($base -and $base.ContainsKey($r)) { [Math]::Min($base[$r], $counts[$r]) } else { $counts[$r] } }
    $rose = @($rules.Keys | Where-Object { $base -and $base.ContainsKey($_) -and $counts[$_] -gt $base[$_] })
    Write-Baseline $Baseline $new
    "PS1-LINT BASELINE written to $Baseline (counts only go down$(if ($rose.Count) { "; NOT raised for $($rose -join ', '): fix those" }))"
}
