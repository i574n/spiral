function ConvertTo-FamilyProgram([string] $text) {
    $lines = $text.Replace("`r`n", "`n").TrimEnd("`n") -split "`n"
    $out = [Collections.Generic.List[string]]::new()
    $calls = [Collections.Generic.List[string]]::new()
    $i = 0
    while ($i -lt $lines.Count) {
        $line = $lines[$i]
        if ($line -match '^///') { $i++; continue }
        if ($line -notmatch '^:# ') { $out.Add($line); $i++; continue }
        $body = [Collections.Generic.List[string]]::new()
        $i++
        while ($i -lt $lines.Count -and ($lines[$i] -eq '' -or $lines[$i] -match '^\s')) { $body.Add($lines[$i]); $i++ }
        while ($body.Count -and $body[$body.Count - 1] -eq '') { $body.RemoveAt($body.Count - 1) }
        $name = [regex]::Match($line, '^:# (\w+)').Groups[1].Value
        $plain = $line -match '^:# \w+ =$' -and $body.Count -and $body[$body.Count - 1] -match '^    program \(\) \|> _assert_eq \S.*$'
        if (-not $plain) { continue }
        $body[$body.Count - 1] = '    program ()'
        $out.Add(":= ${name}_case () =")
        $out.AddRange($body)
        $out.Add('')
        $calls.Add("${name}_case")
    }
    if ($calls.Count -eq 0) { return $null }
    $out.Add(':= main () : i32 =')
    foreach ($c in $calls) { $out.Add("    ~~ $c () |> ignore") }
    $out.Add('    0i32')
    [pscustomobject]@{ Text = ($out -join "`n") + "`n"; Cases = $calls.Count }
}

function New-FamilyPrograms([string] $BundleRoot, [string] $Target) {
    $families = Join-Path $BundleRoot 'tests/families'
    $repo = (Resolve-Path (Join-Path $BundleRoot '../..')).Path -replace '\\', '/'
    foreach ($f in Get-ChildItem -LiteralPath $families -Filter '*.spi' | Sort-Object Name) {
        $program = ConvertTo-FamilyProgram ([IO.File]::ReadAllText($f.FullName))
        if (-not $program) { continue }
        $dir = Join-Path $Target $f.BaseName
        New-Item -ItemType Directory -Force $dir | Out-Null
        [IO.File]::WriteAllText((Join-Path $dir 'main.spi'), $program.Text)
        [IO.File]::WriteAllText((Join-Path $dir 'package.spiproj'), "packageDir: $repo/lib`npackages:`n    |core-`n    spiral-`nmodules:`n    main`n")
        [pscustomobject]@{ Directory = $dir; Cases = $program.Cases }
    }
}
