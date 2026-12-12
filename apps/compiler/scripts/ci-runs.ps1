param([long] $RunId = 0, [string] $Repo = 'i574n/spiral')
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'env.ps1')
if (-not $RunId) {
    $runs = gh run list -R $Repo --workflow gh-pages.yml -L 20 --json 'databaseId,event,status,conclusion,createdAt' | ConvertFrom-Json
    $candidate = $runs | Where-Object { $_.event -in 'schedule', 'workflow_dispatch' -and $_.status -eq 'completed' } | Select-Object -First 1
    if (-not $candidate) { throw "no completed compiler job run in the last 20 runs of $Repo" }
    $RunId = $candidate.databaseId
}
$target = Join-Path (Get-SpiralCacheDir) "runs/ci-$RunId"
if (-not (Test-Path $target)) {
    New-Item -ItemType Directory -Force $target | Out-Null
    gh run download $RunId -R $Repo -n compiler-oracle -D $target
    if ($LASTEXITCODE -ne 0) { Remove-Item -LiteralPath $target -Recurse -Force; throw "gh run download $RunId failed (the job uploads compiler-oracle only once it starts)" }
}
"ci run $RunId -> $target"
. (Join-Path $PSScriptRoot 'results-path.ps1')
Get-ChildItem $target -Recurse -Include results.spi, results.tsv | Group-Object { $_.Directory.FullName } | ForEach-Object { $file = $_.Group | Sort-Object { $_.Extension -ne '.spi' } | Select-Object -First 1; "  $($_.Name) ($(@(Import-RunResultsFile $file.FullName).Count) rows, $($file.Name))" }
$outputDiff = Get-ChildItem $target -Recurse -Filter samples-output.diff | Select-Object -First 1
if ($outputDiff) {
    $changed = @(Select-String -LiteralPath $outputDiff.FullName -Pattern '^diff --git a/(\S+)' | ForEach-Object { $_.Matches[0].Groups[1].Value })
    "  $($outputDiff.FullName): $($changed.Count) committed outputs differ on the runner"
    $changed | Group-Object { [IO.Path]::GetExtension($_) } | Sort-Object Count -Descending | ForEach-Object { "    $($_.Name) $($_.Count)" }
}
