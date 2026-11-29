open System
open System.IO
open Spiral.spiral_compiler
open Spiral.spiral_compiler.FormatterFlatten

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "FLAT_ROOT")
let out = Environment.GetEnvironmentVariable "FLAT_OUT"

let causeText (c : Unflattenable) =
    match c with
    | MultilineLiteralOrComment -> "multiline-literal-or-comment"
    | CommentWithDelimiters -> "comment-with-delimiters"
    | IndentationBelowBlock -> "indentation-below-block"

let blockRows (b : FlatBlock) =
    match b with
    | Flattened (lines, _) -> lines |> List.map (function Kept text -> "kept\t" + text | Joined (text, _, _) -> "joined\t" + text)
    | Refused (cause, first, _) -> [ $"refused\t{causeText cause}\t{first}" ]

let skip (path : string) =
    let p = path.Replace('\\', '/')
    p.Contains "/node_modules/" || p.Contains "/.git/" || p.Contains "/bin/" || p.Contains "/obj/" || p.Contains "/target/" || p.Contains "/deps/" || p.Contains "/_build/"

let files =
    Directory.EnumerateFiles(root, "*.spi", SearchOption.AllDirectories)
    |> Seq.filter (skip >> not)
    |> Seq.sort
    |> List.ofSeq

let mutable failures = 0
let rows =
    files
    |> List.collect (fun file ->
        let rel = Path.GetRelativePath(root, file).Replace('\\', '/')
        try
            let source = FormatterLexed.lexText file (FormatterCli.editionOf file) (File.ReadAllText file)
            let _, blocks = flatten source
            blocks |> List.mapi (fun i b -> blockRows b |> List.map (fun r -> $"{rel}\t{i}\t{r}")) |> List.concat
        with e ->
            failures <- failures + 1
            [ $"{rel}\t-\tdump-error\t{e.GetType().Name}" ])

File.WriteAllLines(out, rows)
let corpus =
    files |> List.map File.ReadAllBytes |> Array.concat |> Security.Cryptography.SHA256.HashData |> Convert.ToHexString
printfn "flat-dump files %d rows %d dump-errors %d corpus16 %s" files.Length rows.Length failures (corpus.Substring(0, 16).ToLowerInvariant())
