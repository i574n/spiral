open System
open System.IO
open Spiral.spiral_compiler
open Spiral.spiral_compiler.FormatterLexed
open Spiral.spiral_compiler.FormatterFlatten
open Spiral.spiral_compiler.FormatterLayout

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let listOut = Environment.GetEnvironmentVariable "ORACLE_LIST_OUT"

let escaped (s : string) = s.Replace("\\", "\\\\").Replace("\t", "\\t").Replace("\n", "\\n").Replace("|", "\\p")

let clear () =
    authoredBreaks.Value.Clear ()
    syntheticTokens.Value.Clear ()
    tokenLines.Value.Clear ()
    relaidSpans.Value.Clear ()
    sourceLineTable.Value <- [||]
    sourceLineTokens.Value <- [||]

let shownBlock (lines : LaidLine list) = lines |> List.map (fun l -> $"{l.Indent}:{escaped l.Text}") |> String.concat "|"

let joinedRows (prefix : string) (text : string) (lineStarts : (string * bool) list) (sourceLines : (int * string option * string list) list) =
    match lexLine lex_state_init text with
    | Code (0, lexemes, tail), _ when tail.Text.Trim().Length = 0 ->
        markAuthoredBreaks lexemes lineStarts sourceLines
        let nodes = mergeAll (fst (nodesOf (List.ofArray lexemes)))
        let kept = shownBlock (layoutBlock 0 nodes)
        clear ()
        let free = shownBlock (layoutBlock 0 nodes)
        clear ()
        [ prefix + "kept\t" + kept; prefix + "free\t" + free ]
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
printfn "block files %d dumped %d rows %d errors %d" files.Length done'.Count rows.Length failures
