param([string] $Out = '', [int] $Limit = 0, [int] $SampleSeconds = 60)
$ErrorActionPreference = 'Stop'
$BundleRoot = Split-Path $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')
Set-StrictMode -Off
if (-not $Out) { $Out = Join-Path ([IO.Path]::GetTempPath()) "peval-parity-$PID" }
$Out = $Out -replace '\\', '/'
$dotnet = Resolve-SpiralDotnet
$dll = Get-SpiralCompilerDll 'single-flight'
$bin = Split-Path $dll
$tools = Get-SpiralNativeTools
$repo = (Resolve-Path (Join-Path $BundleRoot '../..')).Path -replace '\\', '/'
if (-not $env:SPIRAL_COMPILER_PACKAGE_DIR) { $env:SPIRAL_COMPILER_PACKAGE_DIR = Get-SpiralPackageDir }
$env:SPIRAL_LIB_ROOT = "$repo/lib"
$work = "$Out/spi"; $dumps = "$Out/residual"
foreach ($d in $work, $dumps) { if (Test-Path -LiteralPath $d) { Remove-Item -LiteralPath $d -Recurse -Force } }
New-Item -ItemType Directory -Force $Out, $dumps | Out-Null
Copy-SpiralCompilerPackage $work
$hash = { param($path) (Get-FileHash -LiteralPath $path).Hash.Substring(0, 16) }
"PREFLIGHT F# compiler $((Get-Content (Join-Path $bin 'build-identity.json') -Raw | ConvertFrom-Json).sourceSha16) | Spiral peval_core.spi $(& $hash "$work/peval_core.spi") | peval_lower.spi $(& $hash "$work/peval_lower.spi") | peval_oracle.spi $(& $hash "$work/peval_oracle.spi")"

$driver = @'
:< sm'_operators

:~ row (pair : (string * string) * string) : string =
    := (text, fsharp), prepass = pair
    := parts = sm'::split_list "\n<<<lib " text
    := program = ?= parts ?| | x :: _ => x | [] => ""
    := libs = listm::map (\ (part : string) => ?= sm'::split_list ">>>\n" part ?| | name :: rest => name, sm'::split_list "\n" (sm'::concat_list ">>>\n" rest) | [] => "", []) (?= parts ?| | _ :: rest => rest | [] => [])
    := spiral = peval_lower::peval_lines_libs [] libs (sm'::split_list "\n" program)
    ? sm'::starts_with "refused" spiral ?> "refused\t" ++# spiral
    |? sm'::starts_with "parse failed" spiral ?> "refused\t" ++# spiral
    |: (?= peval_oracle::compare_dumps fsharp spiral ?| | peval_oracle::Same => "same\t" ++# (?= peval_oracle::compare_dumps_with !+ fsharp spiral ?| | peval_oracle::Same => "typed" | tv => "untyped " ++# peval_oracle::verdict_text tv) | v => "differ\t" ++# peval_oracle::verdict_text v ++# "\tLOCALIZE " ++# (? prepass = "" ?> "no prepass rows" |: peval_localize::localize_program libs (sm'::split_list "\n" program) (sm'::split_list "\n" prepass)))

:= main () : i32 =
    ?= env::command_line_arguments () ?|
    | sources :: fsharp :: prepass :: output :: _ =>
        := texts = sm'::split_list "\n=====\n" (file_system::read_all_text sources)
        := dumps = sm'::split_list "\n=====\n" (file_system::read_all_text fsharp)
        := preps = sm'::split_list "\n=====\n" (file_system::read_all_text prepass)
        file_system::write_all_text output (sm'::concat_list "\n" (listm::map row (listm::zip (listm::zip texts dumps) preps)))
        0i32
    | _ => 2i32
'@
Set-SpiralWorkManifest $work "$repo/lib" 'peval_driver'
[IO.File]::WriteAllText("$work/peval_driver.spi", $driver.Replace("`r`n", "`n"))
Push-Location $work
try { $log = @(& $dotnet $dll --backend Rust peval_driver.spi "$Out/peval_driver.rs" 2>&1 | ForEach-Object { "$_" }) } finally { Pop-Location }
if (-not (Test-Path "$Out/peval_driver.rs")) { "VERDICT peval-parity: VOID (the driver did not compile)"; $log | Where-Object { $_ -notmatch 'WTY-' } | Select-Object -Last 8 | ForEach-Object { "    ! $_" }; exit 75 }
$exe = "$Out/peval_driver$(if ($IsWindows) { '.exe' })"
$rlog = @(& $tools.Rustc -C opt-level=2 --edition 2021 -A warnings --crate-name peval_driver -o $exe "$Out/peval_driver.rs" 2>&1 | ForEach-Object { "$_" })
if (-not (Test-Path $exe)) { "VERDICT peval-parity: VOID (rustc failed on the driver)"; $rlog | Where-Object { $_ -match '^error' } | Select-Object -First 4 | ForEach-Object { "    ! $_" }; exit 75 }
"=== driver built: $exe"

$samples = @(Get-ChildItem (Join-Path $BundleRoot 'samples') -Directory | Where-Object { Test-Path (Join-Path $_.FullName 'main.spi') } | Sort-Object Name)
if ($Limit -gt 0) { $samples = @($samples | Select-Object -First $Limit) }
$texts = [Collections.Generic.List[string]]::new(); $fs = [Collections.Generic.List[string]]::new(); $names = [Collections.Generic.List[string]]::new(); $noDump = [Collections.Generic.List[string]]::new()
$libRoot = "$repo/lib/spiral"
function Get-LibOrder([string] $text, [hashtable] $seen, [Collections.Generic.List[string]] $order) {
    $named = @([regex]::Matches($text, "(?<![A-Za-z0-9_'])([a-z_][A-Za-z0-9_']*)::") | ForEach-Object { $_.Groups[1].Value })
    $opened = @([regex]::Matches($text, "(?m)^\s*(?::<|open)\s+([A-Za-z_][A-Za-z0-9_']*)") | ForEach-Object { $_.Groups[1].Value })
    foreach ($m in @($opened + $named | Select-Object -Unique)) {
        if ($seen.ContainsKey($m)) { continue }
        $seen[$m] = $true
        $file = Join-Path $libRoot "$m.spi"
        if (-not (Test-Path -LiteralPath $file)) { continue }
        $body = [IO.File]::ReadAllText($file).Replace("`r`n", "`n").TrimEnd("`n")
        Get-LibOrder $body $seen $order
        $order.Add("$m>>>`n$body")
    }
}
$sw = [Diagnostics.Stopwatch]::StartNew()
foreach ($s in $samples) {
    $dir = Join-Path $dumps $s.Name; New-Item -ItemType Directory -Force $dir | Out-Null
    $env:SPIRAL_RESIDUAL_OUT = $dir
    $p = Start-Process -FilePath $dotnet -ArgumentList @("`"$dll`"", '--backend', 'C', "`"$(Join-Path $s.FullName 'main.spi')`"", "`"$dir/out.c`"") -NoNewWindow -PassThru -RedirectStandardOutput "$dir/compile.out" -RedirectStandardError "$dir/compile.err"
    if (-not $p.WaitForExit($SampleSeconds * 1000)) { $p.Kill($true); $noDump.Add("$($s.Name)=timeout"); continue }
    $res = @(Get-ChildItem $dir -Filter '*.residual' -File)
    if ($res.Count -ne 1) { $noDump.Add("$($s.Name)=residual files $($res.Count), exit $($p.ExitCode)"); continue }
    $names.Add($s.Name); $mainText = [IO.File]::ReadAllText((Join-Path $s.FullName 'main.spi')).Replace("`r`n", "`n").TrimEnd("`n"); $libOrder = [Collections.Generic.List[string]]::new(); Get-LibOrder $mainText @{} $libOrder; $texts.Add((@($mainText) + @($libOrder | ForEach-Object { "<<<lib $_" })) -join "`n"); $fs.Add([IO.File]::ReadAllText($res[0].FullName).Replace("`r`n", "`n").TrimEnd("`n"))
}
$env:SPIRAL_RESIDUAL_OUT = $null
"=== F# residual dumps: $($names.Count) of $($samples.Count) samples in $([int]$sw.Elapsed.TotalSeconds) s; no dump: $($noDump.Count)"
$noDump | Select-Object -First 6 | ForEach-Object { "    no dump: $_" }
if ($names.Count -eq 0) { 'VERDICT peval-parity: VOID (no F# residual dump)'; exit 75 }
[IO.File]::WriteAllText("$Out/sources.txt", (($texts -join "`n=====`n") -replace '[^\x00-\x7F]', '?')); [IO.File]::WriteAllText("$Out/fsharp.txt", (($fs -join "`n=====`n") -replace '[^\x00-\x7F]', '?'))
$oracleFsx = "$($PSScriptRoot.Replace('\', '/'))/self-hosted-oracles/prepass-dump.fsx"
$refs = @(Get-ChildItem $bin -Filter '*.dll' | Where-Object { $_.Name -match '^(FSharp\.Control\.AsyncSeq|FParsec|Hopac|Supervisor)' } | ForEach-Object { "#r `"$($_.FullName.Replace('\', '/'))`"" })
[IO.File]::WriteAllLines("$Out/oracle.fsx", [string[]]($refs + "#r `"$($bin.Replace('\', '/'))/SpiralCompilerCore.dll`"" + "#load `"$oracleFsx`""))
$env:ORACLE_ROOT = $repo; $env:ORACLE_OUT = "$Out/prepass.tsv"; $env:ORACLE_ROOTS = (@($names | ForEach-Object { Join-Path $BundleRoot "samples/$_" }) -join ';')
$osw = [Diagnostics.Stopwatch]::StartNew()
$olog = @(& $dotnet fsi --quiet "$Out/oracle.fsx" 2>&1 | ForEach-Object { "$_" })
"=== prepass oracle exit $LASTEXITCODE in $([int]$osw.Elapsed.TotalSeconds) s: $($olog | Select-Object -Last 1)"
$byProg = @{}
if (Test-Path "$Out/prepass.tsv") {
    foreach ($l in [IO.File]::ReadAllLines("$Out/prepass.tsv")) {
        $c = $l -split "`t", 3
        if ($c.Count -eq 3 -and $c[1] -like 'term.*' -and -not $c[2].StartsWith('TRUNCATED')) {
            $k = ($c[0].TrimEnd('/') -split '/')[-1]
            if (-not $byProg.ContainsKey($k)) { $byProg[$k] = [Collections.Generic.List[string]]::new() }
            $byProg[$k].Add($c[2])
        }
    }
}
"=== prepass rows for $($byProg.Count) of $($names.Count) programs"
$preps = @($names | ForEach-Object { if ($byProg.ContainsKey($_)) { $byProg[$_] -join "`n" } else { '' } })
[IO.File]::WriteAllText("$Out/prepass.txt", (($preps -join "`n=====`n") -replace '[^\x00-\x7F]', '?'))
& $exe "$Out/sources.txt" "$Out/fsharp.txt" "$Out/prepass.txt" "$Out/rows.txt" | Out-Null
if (-not (Test-Path "$Out/rows.txt")) { 'VERDICT peval-parity: VOID (the driver wrote no rows)'; exit 75 }
$rows = @([IO.File]::ReadAllLines("$Out/rows.txt"))
$table = for ($i = 0; $i -lt $rows.Count; $i++) { $f = $rows[$i] -split "`t", 2; [pscustomobject]@{ Sample = $names[$i]; Kind = $f[0]; Detail = $(if ($f.Count -gt 1) { $f[1] } else { '' }) } }
$same = @($table | Where-Object Kind -eq 'same'); $differ = @($table | Where-Object Kind -eq 'differ'); $refused = @($table | Where-Object Kind -eq 'refused')
"=== compared $($table.Count): same $($same.Count), differ $($differ.Count), refused by the Spiral PartEval $($refused.Count)"
"=== refusal reasons (top 15):"
$refused | ForEach-Object { ($_.Detail -replace '^refused:\s*', '' -replace '\s+', ' ') -replace '(.{0,90}).*', '$1' } | Group-Object | Sort-Object Count -Descending | Select-Object -First 15 | ForEach-Object { "    $($_.Count) $($_.Name)" }
"=== same: $(($same | ForEach-Object Sample) -join ', ')"
"=== first differences (up to 12):"
$differ | Select-Object -First 12 | ForEach-Object { "    $($_.Sample): $($_.Detail.Substring(0, [Math]::Min(200, $_.Detail.Length)))" }
$table | ForEach-Object { "$($_.Sample)`t$($_.Kind)`t$($_.Detail)" } | Set-Content "$Out/table.tsv"
$loc = @($differ | ForEach-Object { $i = $_.Detail.IndexOf("`tLOCALIZE "); [pscustomobject]@{ Sample = $_.Sample; Line = $(if ($i -ge 0) { $_.Detail.Substring($i + 10) } else { 'no localizer line' }) } })
$agree = @($loc | Where-Object { $_.Line -like 'joins agree*' }); $apart = @($loc | Where-Object { $_.Line -like 'joins only*' })
"=== localize: differ $($loc.Count): joins agree $($agree.Count), joins disagree $($apart.Count), other $($loc.Count - $agree.Count - $apart.Count)"
$apart | ForEach-Object { "    $($_.Sample): $($_.Line.Substring(0, [Math]::Min(300, $_.Line.Length)))" }
@($loc | Where-Object { $_.Line -notlike 'joins *' }) | Select-Object -First 8 | ForEach-Object { "    other $($_.Sample): $($_.Line.Substring(0, [Math]::Min(200, $_.Line.Length)))" }
"VERDICT peval-localize: DONE (differ $($loc.Count): joins agree $($agree.Count), disagree $($apart.Count); a diagnostic, nothing lands)""VERDICT peval-parity: DONE (examples suite: same $($same.Count), differ $($differ.Count), refused $($refused.Count) of $($table.Count) with an F# residual dump; a measurement, nothing lands)"
