open System
open System.IO
open Spiral.spiral_compiler
open Spiral.spiral_compiler.FormatterLexed
open Spiral.spiral_compiler.FormatterFlatten
open Spiral.spiral_compiler.FormatterLayout

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let listOut = Environment.GetEnvironmentVariable "ORACLE_LIST_OUT"

let visible (text : string) = text.Replace("\u0001", "⟦B⟧").Replace("\u0002", "⟦S⟧")
let ints (xs : int seq) = xs |> Seq.map string |> String.concat ","

let joinedRows (prefix : string) (text : string) (lineStarts : (string * bool) list) (sourceLines : (int * string option * string list) list) =
    match lexLine lex_state_init text with
    | Code (0, lexemes, tail), _ when tail.Text.Trim().Length = 0 ->
        markAuthoredBreaks lexemes lineStarts sourceLines
        let indexOf (from : int) = lexemes |> Array.findIndex (fun l -> l.Span.From = from)
        let breaks = authoredBreaks.Value |> Seq.map indexOf |> Seq.sort |> List.ofSeq
        let synthetic = syntheticTokens.Value |> Seq.map indexOf |> Seq.sort |> List.ofSeq
        let lines = tokenLines.Value |> Seq.map (fun kv -> indexOf kv.Key, kv.Value) |> Seq.sortBy fst |> List.ofSeq
        let counts = sourceLineTokens.Value |> List.ofArray
        let aligned = counts.Length = sourceLines.Length && (sourceLines.Length > 0 || not (breaks.IsEmpty && synthetic.IsEmpty && lines.IsEmpty))
        let marking =
            if aligned then
                [ prefix + "aligned\tTrue"
                  prefix + "breaks\t" + ints breaks
                  prefix + "synthetic\t" + ints synthetic
                  prefix + "lines\t" + (lines |> List.map (fun (i, line) -> $"{i}:{line}") |> String.concat ",")
                  prefix + "counts\t" + ints counts ]
            else [ prefix + "aligned\tFalse" ]
        let inlined = inlineText (fst (nodesOf (List.ofArray lexemes)))
        let rows =
            marking @ [ prefix + "inline\t" + visible inlined
                        prefix + "stripped\t" + stripMarks inlined
                        prefix + "dropped\t" + dropSyntheticParentheses inlined ]
        authoredBreaks.Value.Clear ()
        syntheticTokens.Value.Clear ()
        tokenLines.Value.Clear ()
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
printfn "marks files %d dumped %d rows %d errors %d" files.Length done'.Count rows.Length failures
