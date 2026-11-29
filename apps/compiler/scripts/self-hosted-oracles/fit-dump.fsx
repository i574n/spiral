open System
open System.IO
open Spiral.spiral_compiler
open Spiral.spiral_compiler.FormatterLexed
open Spiral.spiral_compiler.FormatterLayout

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let listOut = Environment.GetEnvironmentVariable "ORACLE_LIST_OUT"

let lexemeText (l : Lexeme) = gapBefore l + l.Text.Text

let rec nodesText (ns : Node list) =
    ns
    |> List.map (function
        | Leaf l -> lexemeText l
        | Group (o, inner, c) -> "[" + lexemeText o + "|" + nodesText inner + "|" + lexemeText c + "]")
    |> String.concat ","

let listsText (segs : Node list list) = $"{segs.Length}|" + (segs |> List.map nodesText |> String.concat " ‖ ")

let lineRows (rel : string) (number : int) (lexemes : Lexeme list) =
    let raw, _ = nodesOf lexemes
    let key = $"{rel}\t{number}\t"
    let complete = inlineComplete raw
    let lead, comments = withoutLeadingGap raw
    let arms = splitArms raw
    let top = match indexOfTop (isOperator "=") raw with Some i -> string i | None -> "-1"
    [ key + "bare\t" + nodesText (bareTrailingLambda raw)
      key + "complete\t" + complete
      key + "split\t" + listsText (splitOn (isOperator ",") raw)
      key + "statement\t" + string (isStatement raw)
      key + "statements\t" + listsText (statements raw)
      key + "topcomma\t" + string (hasTopComma raw)
      key + "keyword\t" + string (startsWithKeyword raw)
      key + "unwrap\t" + nodesText (unwrapBody raw)
      key + "fits\t" + string (fits 0 complete)
      key + "top\t" + top
      key + "lead\t" + nodesText lead + "|" + String.concat "," comments
      key + "arms\t" + $"{arms.Length}|" + (arms |> List.map (fun (cs, ns) -> String.concat "," cs + "=>" + nodesText ns) |> String.concat " ‖ ") ]

let skip (path : string) =
    let p = path.Replace('\\', '/')
    p.Contains "/node_modules/" || p.Contains "/.git/" || p.Contains "/bin/" || p.Contains "/obj/" || p.Contains "/target/" || p.Contains "/deps/" || p.Contains "/_build/"

let files =
    Directory.EnumerateFiles(root, "*.spi", SearchOption.AllDirectories)
    |> Seq.filter (skip >> not)
    |> Seq.sort
    |> List.ofSeq

let mutable failures = 0
let lexedFiles = ResizeArray<string> ()
let rows =
    files
    |> List.collect (fun file ->
        let rel = Path.GetRelativePath(root, file).Replace('\\', '/')
        try
            let source = lexText file (FormatterCli.editionOf file) (File.ReadAllText file)
            let rows =
                source.SourceLines
                |> List.ofArray
                |> List.collect (fun line ->
                    match line.Shape with
                    | Code (_, lexemes, _) -> lineRows rel line.Number (List.ofArray lexemes)
                    | _ -> [])
            lexedFiles.Add rel
            rows
        with _ ->
            failures <- failures + 1
            [])

File.WriteAllLines(out, rows)
File.WriteAllLines(listOut, lexedFiles)
printfn "fit files %d lexed %d rows %d errors %d" files.Length lexedFiles.Count rows.Length failures
