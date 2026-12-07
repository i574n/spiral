open System
open System.IO
open Spiral.spiral_compiler
open Spiral.spiral_compiler.FormatterLexed
open Spiral.spiral_compiler.FormatterFlatten
open Spiral.spiral_compiler.FormatterLayout
open Spiral.spiral_compiler.FormatterFormat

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
let done' = ResizeArray<string> ()
let rows =
    files
    |> List.collect (fun file ->
        let rel = Path.GetRelativePath(root, file).Replace('\\', '/')
        try
            let edition = FormatterCli.editionOf file
            let text = File.ReadAllText(file).Replace("\r\n", "\n")
            let flat = joinLines (Array.ofList (fst (flatten (lexText file edition text))))
            let shown (mode : string) (input : string) =
                (formatText file edition input).Split '\n' |> Array.mapi (fun i l -> $"{rel}\t{i}\tline\t{mode}\t{escaped l}") |> List.ofArray
            let rows = shown "asis" text @ shown "flat" flat
            done'.Add rel
            rows
        with _ ->
            failures <- failures + 1
            [])

File.WriteAllLines(out, rows)
File.WriteAllLines(listOut, done')
printfn "format files %d dumped %d rows %d errors %d" files.Length done'.Count rows.Length failures
