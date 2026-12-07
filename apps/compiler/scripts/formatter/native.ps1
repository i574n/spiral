param([string] $Install = '')
$ErrorActionPreference = 'Stop'
$spi = (Resolve-Path (Join-Path $PSScriptRoot '../../spi')).Path
$cache = $env:LOCALAPPDATA ?? $env:XDG_CACHE_HOME ?? (Join-Path $HOME '.cache')
$folder = Join-Path $cache 'spiral-bin/tools/spiral-format'
$exe = Join-Path $folder "spiral-format$(if ($IsWindows) { '.exe' })"
$stamp = Join-Path $folder 'sources.txt'

function Get-Sources {
    $seen = [Collections.Generic.SortedSet[string]]::new([StringComparer]::Ordinal)
    $queue = [Collections.Generic.Queue[string]]::new()
    $queue.Enqueue('format_cli')
    while ($queue.Count) {
        $module = $queue.Dequeue()
        $file = "$spi/$module.spi"
        if ($seen.Contains($module) -or -not [IO.File]::Exists($file)) { continue }
        $null = $seen.Add($module)
        foreach ($m in [regex]::Matches([IO.File]::ReadAllText($file), '(?m)\b([a-z]\w*)::|^:< (\w+)')) { $queue.Enqueue($m.Groups[1].Value + $m.Groups[2].Value) }
    }
    $sha = [Security.Cryptography.SHA256]
    $rows = foreach ($module in $seen) { "$module $([Convert]::ToHexString($sha::HashData([IO.File]::ReadAllBytes("$spi/$module.spi"))))" }
    $hash = [Convert]::ToHexString($sha::HashData([Text.Encoding]::ASCII.GetBytes($rows -join "`n"))).Substring(0, 16)
    [pscustomobject]@{ Hash = $hash; Modules = [string[]]@($seen) }
}
function Get-Marks([string[]] $modules) {
    foreach ($module in $modules) {
        $info = [IO.FileInfo]::new("$spi/$module.spi")
        "$module`t$(if ($info.Exists) { $info.Length })`t$(if ($info.Exists) { $info.LastWriteTimeUtc.Ticks })"
    }
}
function Save-Stamp($sources) { [IO.File]::WriteAllLines($stamp, [string[]](@($sources.Hash) + @(Get-Marks $sources.Modules))) }

if ($Install) {
    New-Item -ItemType Directory -Force $folder | Out-Null
    Copy-Item -LiteralPath $Install "$exe.new" -Force
    [IO.File]::Move("$exe.new", $exe, $true)
    $sources = Get-Sources
    Save-Stamp $sources
    "installed $exe $((Get-FileHash -LiteralPath $exe).Hash.Substring(0, 16)) for sources $($sources.Hash), $($sources.Modules.Count) modules"
    return
}
if (-not [IO.File]::Exists($exe) -or -not [IO.File]::Exists($stamp)) { return }
$known = [IO.File]::ReadAllLines($stamp)
$marks = @($known | Select-Object -Skip 1)
if ($marks.Count -and (@(Get-Marks ($marks | ForEach-Object { $_.Split("`t")[0] })) -join "`n") -ceq ($marks -join "`n")) { return $exe }
$sources = Get-Sources
if ($sources.Hash -eq $known[0]) { Save-Stamp $sources; $exe }
