param([string] $Out = '', [string[]] $Inputs = @())
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot '../env.ps1')
if (-not $env:DOTNET_GCgen0size) { $env:DOTNET_GCgen0size = '0x10000000' }
$root = (Resolve-Path (Join-Path $PSScriptRoot '../../../..')).Path
if (-not $Out) { $Out = Join-Path (Get-SpiralCacheDir) 'runs/format-check.txt' }
New-Item -ItemType Directory -Force (Split-Path $Out) | Out-Null
$inputs = if ($Inputs) { $Inputs } else { @(Join-Path $root 'lib') + @(Get-ChildItem (Join-Path $root 'apps') -Directory | ForEach-Object FullName) }
$watch = [Diagnostics.Stopwatch]::StartNew()
$native = & (Join-Path $PSScriptRoot 'native.ps1')
$program = $native ? $native : (Resolve-SpiralDotnet)
$arguments = @($native ? @() : @((Get-SpiralCompilerDll single-flight), 'format')) + @('--check') + $inputs
$lines = @(& $program @arguments 2>&1 | ForEach-Object { "$_" })
$exit = $LASTEXITCODE
[IO.File]::WriteAllText($Out, ($lines -join "`n") + "`n")
$changed = @($lines | Where-Object { $_.StartsWith('would change: ') }).Count
$over = @($lines | Where-Object { $_ -match ': over-120 ' }).Count
"format --check exit $exit in $([int]$watch.Elapsed.TotalSeconds) s: $changed files would change, $over lines over 120 (report $Out)"
$negativeFixtures = @(
    'compiler/samples/contract_parser_error/main.spi'
    'compiler/samples/keyword_as_local_name_negative/main.spi'
    'compiler/samples/multiline_triple_string_under_indented/main.spi'
    'compiler/samples/multiline_triple_string_unterminated/main.spi'
    'compiler/samples/package_sibling_parse_error_negative/other.spi'
)
$errors = @($lines | Where-Object { $_.StartsWith('format error: ') } | ForEach-Object { $_.Replace('\', '/') })
$refused = @($negativeFixtures | Where-Object { $fixture = $_; $errors | Where-Object { $_.Contains($fixture + ':') -and $_.EndsWith('this block does not parse, so format kept it as written') } })
$scanned = @($negativeFixtures | Where-Object { $absolute = ((Join-Path $root 'apps') + '/' + $_).Replace('\', '/'); $inputs | Where-Object { $prefix = ((Resolve-Path -LiteralPath $_ -ErrorAction Ignore).Path ?? $_).Replace('\', '/').TrimEnd('/'); $absolute -eq $prefix -or $absolute.StartsWith($prefix + '/') } })
$unexpected = @($errors | Where-Object { $e = $_; -not ($negativeFixtures | Where-Object { $e.Contains($_ + ':') }) })
"format errors $($errors.Count): named negative fixtures refused as expected $($refused.Count) of $($scanned.Count) scanned; unexpected $($unexpected.Count)"
$unexpected | Select-Object -First 10 | ForEach-Object { "  unexpected: $_" }
$negativeFixtures | Where-Object { $_ -in $scanned -and $_ -notin $refused } | ForEach-Object { "  NAMED FIXTURE NOT REFUSED (it now parses or failed differently): $_" }
exit 0
