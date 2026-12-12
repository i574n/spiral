function Resolve-Results([string] $run) {
    if (Test-Path $run -PathType Leaf) { return $run }
    if (Test-Path $run -PathType Container) {
        foreach ($name in 'results.spi', 'results.tsv') { $direct = Join-Path $run $name; if (Test-Path $direct) { return $direct } }
        foreach ($name in 'results.spi', 'results.tsv') {
            $nested = Get-ChildItem $run -Recurse -Filter $name | Where-Object { $_.Directory.Name -like 'single-flight-*' } | Select-Object -First 1
            if ($nested) { return $nested.FullName }
        }
    }
    $cached = Join-Path $env:LOCALAPPDATA "spiral-bin\runs\$run"
    $spi = Join-Path $cached 'results.spi'
    if (Test-Path -LiteralPath $spi) { $spi } else { Join-Path $cached 'results.tsv' }
}

$script:ResultColumns = 'id', 'backend', 'suite', 'compile', 'compile_ms', 'residual', 'native', 'native_ms', 'exit', 'stdout', 'oracle', 'baseline', 'detail', 'run_ms'
$script:ExpectedColumns = 'id', 'backend', 'compile', 'residual', 'native', 'exit', 'stdout'

$script:RowUnions = @'
///- --no-respell
union compile_status =
    | CompileOk :: compile_status | CompileEmitted :: compile_status | CompileError :: compile_status
    | CompileTimeout :: compile_status | CompileCrash :: compile_status | CompileOther :: string -> compile_status

union native_run =
    | NativeNotRun :: native_run | NativeRan :: native_run | NativeBuildFail :: native_run | NativeOther :: string -> native_run

union run_ms =
    | MsNone :: run_ms | Ms :: i32 -> run_ms

union run_exit =
    | ExitNone :: run_exit | Exited :: i32 -> run_exit | ExitTimedOut :: run_exit
'@

$script:ResultModel = $script:RowUnions + @'

union result_row =
    | ResultRow :: string * string * string * compile_status * i32 * string * native_run * run_ms * run_exit * string * string * string * string * run_ms -> result_row
'@

$script:ExpectedModel = $script:RowUnions + @'

union expected_row =
    | ExpectedRow :: string * string * compile_status * string * native_run * run_exit * string -> expected_row
'@

function ConvertTo-SpiralString([string] $text) { '"' + $text.Replace('\', '\\').Replace('"', '\"') + '"' }
function ConvertTo-SpiralCompile([string] $v) { switch -CaseSensitive ($v) { 'ok' { 'CompileOk' } 'emitted' { 'CompileEmitted' } 'error' { 'CompileError' } 'timeout' { 'CompileTimeout' } 'crash' { 'CompileCrash' } default { "(CompileOther $(ConvertTo-SpiralString $v))" } } }
function ConvertTo-SpiralNative([string] $v) { switch -CaseSensitive ($v) { '' { 'NativeNotRun' } 'ran' { 'NativeRan' } 'build-fail' { 'NativeBuildFail' } default { "(NativeOther $(ConvertTo-SpiralString $v))" } } }
function ConvertTo-SpiralMs([string] $v) { if ($v -eq '') { 'MsNone' } elseif ($v -match '^-?\d+$') { "(Ms $($v)i32)" } else { throw "results: '$v' is not a millisecond count" } }
function ConvertTo-SpiralExit([string] $v) { if ($v -eq '') { 'ExitNone' } elseif ($v -ceq 'timeout') { 'ExitTimedOut' } elseif ($v -match '^-?\d+$') { "(Exited $($v)i32)" } else { throw "results: exit '$v' is neither a code nor timeout" } }
function ConvertFrom-SpiralCompile($v) { switch ($v.Name) { 'CompileOk' { 'ok' } 'CompileEmitted' { 'emitted' } 'CompileError' { 'error' } 'CompileTimeout' { 'timeout' } 'CompileCrash' { 'crash' } 'CompileOther' { $v.Arg.Value } } }
function ConvertFrom-SpiralNative($v) { switch ($v.Name) { 'NativeNotRun' { '' } 'NativeRan' { 'ran' } 'NativeBuildFail' { 'build-fail' } 'NativeOther' { $v.Arg.Value } } }
function ConvertFrom-SpiralMs($v) { if ($v.Name -eq 'Ms') { "$($v.Arg.Value)" } else { '' } }
function ConvertFrom-SpiralExit($v) { switch ($v.Name) { 'ExitNone' { '' } 'ExitTimedOut' { 'timeout' } 'Exited' { "$($v.Arg.Value)" } } }

function ConvertTo-SpiralResultRow($source) {
    $row = [ordered]@{}; foreach ($col in $script:ResultColumns) { $row[$col] = [string]$source.$col }
    if ($row.compile_ms -notmatch '^-?\d+$') { throw "results: compile_ms '$($row.compile_ms)' is not a count" }
    $fields = @(
        (ConvertTo-SpiralString $row.id), (ConvertTo-SpiralString $row.backend), (ConvertTo-SpiralString $row.suite), (ConvertTo-SpiralCompile $row.compile), "$($row.compile_ms)i32",
        (ConvertTo-SpiralString $row.residual), (ConvertTo-SpiralNative $row.native), (ConvertTo-SpiralMs $row.native_ms), (ConvertTo-SpiralExit $row.exit), (ConvertTo-SpiralString $row.stdout),
        (ConvertTo-SpiralString $row.oracle), (ConvertTo-SpiralString $row.baseline), (ConvertTo-SpiralString $row.detail), (ConvertTo-SpiralMs $row.run_ms)
    )
    "ResultRow ($($fields -join ', '))"
}

function ConvertTo-SpiralExpectedRow($source) {
    $row = [ordered]@{}; foreach ($col in $script:ExpectedColumns) { $row[$col] = [string]$source.$col }
    $fields = @(
        (ConvertTo-SpiralString $row.id), (ConvertTo-SpiralString $row.backend), (ConvertTo-SpiralCompile $row.compile), (ConvertTo-SpiralString $row.residual),
        (ConvertTo-SpiralNative $row.native), (ConvertTo-SpiralExit $row.exit), (ConvertTo-SpiralString $row.stdout)
    )
    "ExpectedRow ($($fields -join ', '))"
}

function Write-SpiralRowFile([string] $Model, [string] $Prefix, [scriptblock] $Convert, [object[]] $Rows, [string] $Path) {
    $lines = [Collections.Generic.List[string]]::new()
    foreach ($line in $Model -split "`r?`n") { $lines.Add($line) }
    $n = 0
    foreach ($row in $Rows) { $lines.Add("inl $($Prefix)_$n () = $(& $Convert $row)"); $n++ }
    [IO.File]::WriteAllText($Path, ($lines -join "`n") + "`n")
}
function Write-SpiralResults([object[]] $Rows, [string] $Path) { Write-SpiralRowFile $script:ResultModel 'result' { param($r) ConvertTo-SpiralResultRow $r } $Rows $Path }
function Write-SpiralExpected([object[]] $Rows, [string] $Path) { Write-SpiralRowFile $script:ExpectedModel 'expected' { param($r) ConvertTo-SpiralExpectedRow $r } $Rows $Path }

$script:SpiralRowToken = [regex]::new('"(?<str>(?:[^"\\]|\\.)*)"|\((?<case>[A-Z]\w*) (?:"(?<carg>(?:[^"\\]|\\.)*)"|(?<narg>-?\d+)i32)\)|(?<int>-?\d+)i32|(?<bare>[A-Z]\w*)', 'Compiled')
$script:SpiralUnescape = [regex]::new('\\(.)', 'Compiled')
$script:SpiralBareText = @{
    CompileOk = 'ok'; CompileEmitted = 'emitted'; CompileError = 'error'; CompileTimeout = 'timeout'; CompileCrash = 'crash'
    NativeNotRun = ''; NativeRan = 'ran'; NativeBuildFail = 'build-fail'; MsNone = ''; ExitNone = ''; ExitTimedOut = 'timeout'
}

function Read-SpiralRowTexts([string] $line, [string] $Prefix, [string] $Ctor, [int] $Arity) {
    $head = "inl $($Prefix)_"
    if (-not $line.StartsWith($head)) { return $null }
    $open = $line.IndexOf(" = $Ctor (")
    if ($open -lt 0 -or -not $line.EndsWith(')')) { return $null }
    $start = $open + $Ctor.Length + 5
    $body = $line.Substring($start, $line.Length - $start - 1)
    $texts = [string[]]::new($Arity); $k = 0
    foreach ($m in $script:SpiralRowToken.Matches($body)) {
        if ($k -ge $Arity) { throw "results: a $Ctor has more than $Arity fields" }
        $g = $m.Groups
        $texts[$k] = if ($g['str'].Success) { $script:SpiralUnescape.Replace($g['str'].Value, '$1') }
            elseif ($g['int'].Success) { $g['int'].Value }
            elseif ($g['bare'].Success) { if (-not $script:SpiralBareText.ContainsKey($g['bare'].Value)) { throw "results: unknown case $($g['bare'].Value)" }; $script:SpiralBareText[$g['bare'].Value] }
            elseif ($g['carg'].Success) { $script:SpiralUnescape.Replace($g['carg'].Value, '$1') }
            else { $g['narg'].Value }
        $k++
    }
    if ($k -ne $Arity) { throw "results: a $Ctor has $k fields, not $Arity" }
    , $texts
}

function Read-SpiralResults([string] $Path) {
    $out = [Collections.Generic.List[object]]::new()
    foreach ($line in [IO.File]::ReadLines($Path)) {
        $t = Read-SpiralRowTexts $line 'result' 'ResultRow' 14
        if ($null -eq $t) { continue }
        $out.Add([pscustomobject][ordered]@{ id = $t[0]; backend = $t[1]; suite = $t[2]; compile = $t[3]; compile_ms = $t[4]; residual = $t[5]; native = $t[6]; native_ms = $t[7]; exit = $t[8]; stdout = $t[9]; oracle = $t[10]; baseline = $t[11]; detail = $t[12]; run_ms = $t[13] })
    }
    $out.ToArray()
}

function Read-SpiralExpected([string] $Path) {
    $out = [Collections.Generic.List[object]]::new()
    foreach ($line in [IO.File]::ReadLines($Path)) {
        $t = Read-SpiralRowTexts $line 'expected' 'ExpectedRow' 7
        if ($null -eq $t) { continue }
        $out.Add([pscustomobject][ordered]@{ id = $t[0]; backend = $t[1]; compile = $t[2]; residual = $t[3]; native = $t[4]; exit = $t[5]; stdout = $t[6] })
    }
    $out.ToArray()
}

function Initialize-SpiralRowCells {
if (-not ('SpiralRowCells' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.IO;
using System.Text;

public static class SpiralRowCells {
    static readonly Dictionary<string, string> Bare = new Dictionary<string, string> {
        {"CompileOk", "ok"}, {"CompileEmitted", "emitted"}, {"CompileError", "error"}, {"CompileTimeout", "timeout"}, {"CompileCrash", "crash"},
        {"NativeNotRun", ""}, {"NativeRan", "ran"}, {"NativeBuildFail", "build-fail"}, {"MsNone", ""}, {"ExitNone", ""}, {"ExitTimedOut", "timeout"}
    };

    static string ReadString(string s, ref int i) {
        var sb = new StringBuilder();
        i++;
        while (s[i] != '"') { if (s[i] == '\\') i++; sb.Append(s[i]); i++; }
        i++;
        return sb.ToString();
    }

    static string ReadNumber(string s, ref int i) {
        int start = i;
        if (s[i] == '-') i++;
        while (char.IsDigit(s[i])) i++;
        string n = s.Substring(start, i - start);
        if (string.CompareOrdinal(s, i, "i32", 0, 3) != 0) throw new FormatException("expected i32 at " + i);
        i += 3;
        return n;
    }

    static string ReadField(string s, ref int i) {
        while (s[i] == ' ') i++;
        char c = s[i];
        if (c == '"') return ReadString(s, ref i);
        if (c == '-' || char.IsDigit(c)) return ReadNumber(s, ref i);
        if (c == '(') {
            i++;
            int start = i;
            while (char.IsLetterOrDigit(s[i])) i++;
            i++;
            string arg = s[i] == '"' ? ReadString(s, ref i) : ReadNumber(s, ref i);
            if (s[i] != ')') throw new FormatException("expected ) at " + i);
            i++;
            return arg;
        }
        int nameStart = i;
        while (i < s.Length && char.IsLetterOrDigit(s[i])) i++;
        string name = s.Substring(nameStart, i - nameStart);
        string text;
        if (!Bare.TryGetValue(name, out text)) throw new FormatException("unknown case " + name);
        return text;
    }

    public static List<string[]> Read(string path, string prefix, string ctor, int arity) {
        var rows = new List<string[]>();
        string head = "inl " + prefix + "_";
        string open = " = " + ctor + " (";
        foreach (var line in File.ReadLines(path)) {
            if (!line.StartsWith(head, StringComparison.Ordinal)) continue;
            int at = line.IndexOf(open, StringComparison.Ordinal);
            if (at < 0) continue;
            int i = at + open.Length;
            var cells = new string[arity];
            for (int k = 0; k < arity; k++) {
                cells[k] = ReadField(line, ref i);
                while (line[i] == ' ') i++;
                if (k < arity - 1) { if (line[i] != ',') throw new FormatException("expected , at " + i); i++; }
            }
            if (line[i] != ')') throw new FormatException("expected the row's ) at " + i);
            rows.Add(cells);
        }
        return rows;
    }
}
'@
}
}

function Read-SpiralResultCells([string] $Path) { Initialize-SpiralRowCells; , [SpiralRowCells]::Read($Path, 'result', 'ResultRow', 14) }

function Get-SpiralSuiteShape([string] $Suite) {
    $word = ($Suite -replace '[^A-Za-z0-9]+', '_').Trim('_').ToLowerInvariant()
    [pscustomobject]@{ Type = "$($word)_row"; Ctor = ((Get-Culture).TextInfo.ToTitleCase(($word -replace '_', ' ')) -replace ' ', '') + 'Row' }
}

function Write-SpiralSuiteRows([object[]] $Rows, [string] $Suite, [string] $Path) {
    $shape = Get-SpiralSuiteShape $Suite
    $columns = [Collections.Generic.List[string]]::new()
    foreach ($row in $Rows) { foreach ($p in $row.PSObject.Properties.Name) { if (-not $columns.Contains($p)) { $columns.Add($p) } } }
    $fields = if ($columns.Count -eq 1) { 'string' } else { (@('string') * $columns.Count) -join ' * ' }
    $model = @(
        '///- --no-respell'
        "union $($shape.Type) ="
        "    | $($shape.Ctor) :: $fields -> $($shape.Type)"
        ''
        "inl $($shape.Type)_columns () : list string = [$(($columns | ForEach-Object { ConvertTo-SpiralString $_ }) -join '; ')]"
        ''
    ) -join "`n"
    Write-SpiralRowFile $model $shape.Type { param($r) "$($shape.Ctor) ($(($columns | ForEach-Object { ConvertTo-SpiralString ([string]$r.$_) }) -join ', '))" } $Rows $Path
}

function Write-SpiralBatchJobs([object[]] $Jobs, [string] $Path) {
    Write-SpiralSuiteRows @($Jobs | ForEach-Object { [pscustomobject][ordered]@{ id = [string]$_.id; backend = [string]$_.backend; input = [string]$_.input; output = [string]$_.output; timeout_ms = [string]$_.timeout_ms } }) 'batch_job' $Path
}

function Read-SpiralBatchResults([string] $Path) {
    $byId = @{}
    if (-not (Test-Path -LiteralPath $Path)) { return $byId }
    foreach ($r in (Read-SpiralSuiteRows $Path 'batch_result')) { $byId[[string]$r.id] = @([string]$r.id, [string]$r.status, [string]$r.ms, [string]$r.detail) }
    $byId
}

function Read-SpiralSuiteRows([string] $Path, [string] $Suite) {
    $shape = Get-SpiralSuiteShape $Suite
    $columns = $null
    $out = [Collections.Generic.List[object]]::new()
    foreach ($line in [IO.File]::ReadLines($Path)) {
        if ($line.StartsWith("inl $($shape.Type)_columns () : list string = [")) {
            $columns = @([regex]::Matches($line, '"((?:[^"\\]|\\.)*)"') | ForEach-Object { $script:SpiralUnescape.Replace($_.Groups[1].Value, '$1') })
            continue
        }
        if ($null -eq $columns) { continue }
        $t = Read-SpiralRowTexts $line $shape.Type $shape.Ctor $columns.Count
        if ($null -eq $t) { continue }
        $row = [ordered]@{}; for ($k = 0; $k -lt $columns.Count; $k++) { $row[$columns[$k]] = $t[$k] }
        $out.Add([pscustomobject]$row)
    }
    , $out.ToArray()
}

function Import-RunResultsFile([string] $Path) {
    if ($Path.EndsWith('.spi')) { return Read-SpiralResults $Path }
    @(Import-Csv $Path -Delimiter "`t")
}

function Import-RunResults([string] $Dir) {
    $spi = Join-Path $Dir 'results.spi'
    if (Test-Path -LiteralPath $spi) { return Read-SpiralResults $spi }
    @(Import-Csv (Join-Path $Dir 'results.tsv') -Delimiter "`t")
}
