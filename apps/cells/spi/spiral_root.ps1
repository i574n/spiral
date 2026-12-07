function Get-SpiralRoot([string] $From = $PSScriptRoot) {
    if ($env:SPIRAL_ROOT) { return $env:SPIRAL_ROOT }
    $dir = Get-Item -LiteralPath $From
    while ($dir) {
        if (Test-Path (Join-Path $dir.FullName 'lib/spiral/testing.spi')) { return $dir.FullName }
        if ((Test-Path (Join-Path $dir.FullName 'apps/cells')) -and $dir.Parent) {
            $sibling = Join-Path $dir.Parent.FullName 'spiral'
            if (Test-Path (Join-Path $sibling 'lib/spiral/testing.spi')) { return $sibling }
        }
        $dir = $dir.Parent
    }
    throw "spiral_root.ps1 / no lib/spiral above $From and no sibling spiral checkout beside the Cells home: set SPIRAL_ROOT"
}