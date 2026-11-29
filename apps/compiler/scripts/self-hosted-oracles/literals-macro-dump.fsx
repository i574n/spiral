open System
open System.IO
open Spiral.spiral_compiler
open Spiral.spiral_compiler.FormatterLexed
open Spiral.spiral_compiler.FormatterLayout

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let listOut = Environment.GetEnvironmentVariable "ORACLE_LIST_OUT"

let escaped (s : string) = s.Replace("\\", "\\\\").Replace("\t", "\\t").Replace("\n", "\\n").Replace("|", "\\p")

let skip (path : string) =
    let p = path.Replace('\\', '/')
    p.Contains "/node_modules/" || p.Contains "/.git/" || p.Contains "/bin/" || p.Contains "/obj/" || p.Contains "/target/" || p.Contains "/deps/" || p.Contains "/_build/"

let files =
    Directory.EnumerateFiles(root, "*.spi", SearchOption.AllDirectories)
    |> Seq.filter (skip >> not)
    |> Seq.sort
    |> List.ofSeq

literalSplitting.Enabled <- true
let mutable failures = 0
let listed = ResizeArray<string> ()
let rows =
    files
    |> List.collect (fun file ->
        let rel = Path.GetRelativePath(root, file).Replace('\\', '/')
        try
            let lines = splitLines (File.ReadAllText file)
            let rows =
                lines
                |> Array.mapi (fun index line -> index + 1, line)
                |> Array.filter (fun (_, line) -> line.Length > 120)
                |> Array.map (fun (number, line) ->
                    let pieces = splitMacroLine line
                    $"{rel}\t{number}\tmacro\t{pieces.Length}|" + (pieces |> List.map escaped |> String.concat "|"))
                |> List.ofArray
            listed.Add rel
            rows
        with _ ->
            failures <- failures + 1
            [])

File.WriteAllLines(out, rows)
File.WriteAllLines(listOut, listed)
let split = rows |> List.filter (fun r -> not ((r.Split('\t').[3]).StartsWith "1|")) |> List.length
printfn "literals-macro files %d read %d long-lines %d split %d errors %d" files.Length listed.Count rows.Length split failures
