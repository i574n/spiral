open System
open System.IO
open Spiral.spiral_compiler
open Spiral.spiral_compiler.FormatterLexed
open Spiral.spiral_compiler.FormatterFlatten
open Spiral.spiral_compiler.FormatterLayout

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let listOut = Environment.GetEnvironmentVariable "ORACLE_LIST_OUT"
let indents = [ 0; 4 ]

let escaped (s : string) = s.Replace("\\", "\\\\").Replace("\t", "\\t").Replace("\n", "\\n").Replace("|", "\\p")

let shownLines (lines : LaidLine list option) =
    match lines with
    | Some ls -> ls |> List.map (fun l -> $"{l.Indent}:{escaped l.Text}") |> String.concat "|"
    | None -> "-"

let joinedRows (prefix : string) (text : string) (lineStarts : (string * bool) list) (sourceLines : (int * string option * string list) list) =
    match lexLine lex_state_init text with
    | Code (0, lexemes, tail), _ when tail.Text.Trim().Length = 0 ->
        markAuthoredBreaks lexemes lineStarts sourceLines
        let nodes = fst (nodesOf (List.ofArray lexemes))
        let rows =
            indents |> List.map (fun indent ->
                relaidSpans.Value.Clear ()
                let shown = shownLines (asWrittenStatement indent nodes)
                let relaid = relaidSpans.Value |> Seq.map (fun (a, b) -> $"{a}-{b}") |> String.concat ","
                prefix + $"aswritten.{indent}\t" + shown + "|relaid=" + relaid)
        authoredBreaks.Value.Clear ()
        syntheticTokens.Value.Clear ()
        tokenLines.Value.Clear ()
        relaidSpans.Value.Clear ()
        sourceLineTable.Value <- [||]
        sourceLineTokens.Value <- [||]
        rows
    | _ -> []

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
            let source = lexText file (FormatterCli.editionOf file) (File.ReadAllText file)
            let _, blocks = flatten source
            let rows =
                blocks
                |> List.mapi (fun i b ->
                    match b with
                    | Flattened (lines, _) ->
                        lines |> List.mapi (fun j l ->
                            match l with
                            | Joined (text, starts, sources) -> joinedRows $"{rel}\t{i}\t{j}\t" text starts sources
                            | Kept _ -> [])
                        |> List.concat
                    | Refused _ -> [])
                |> List.concat
            done'.Add rel
            rows
        with _ ->
            failures <- failures + 1
            [])

File.WriteAllLines(out, rows)
File.WriteAllLines(listOut, done')
let kept = rows |> List.filter (fun r -> not ((r.Split('\t').[4]).StartsWith "-|")) |> List.length
let relaid = rows |> List.filter (fun r -> not (r.EndsWith "relaid=")) |> List.length
printfn "aswritten files %d dumped %d rows %d kept-as-written %d relaid %d errors %d" files.Length done'.Count rows.Length kept relaid failures
