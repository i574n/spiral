open System
open System.IO
open Spiral.spiral_compiler
open Spiral.spiral_compiler.FormatterLexed
open Spiral.spiral_compiler.FormatterLayout

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let listOut = Environment.GetEnvironmentVariable "ORACLE_LIST_OUT"
let indents = [ 0; 40; 76 ]

let escaped (s : string) = s.Replace("\\", "\\\\").Replace("\t", "\\t").Replace("\n", "\\n").Replace("|", "\\p")

let rec stringGroups (ns : Node list) =
    ns |> List.collect (function
        | Group (opening, inner, _) as g when opening.Token = TokStringOpen -> g :: stringGroups inner
        | Group (_, inner, _) -> stringGroups inner
        | Leaf _ -> [])

let lineRows (rel : string) (number : int) (lexemes : Lexeme list) =
    let raw, _ = nodesOf lexemes
    let key = $"{rel}\t{number}\t"
    [ yield! lexemes |> List.indexed |> List.choose (fun (i, l) ->
        match l.Token with
        | TokText _ -> Some (key + $"elements.{i}\t" + (textElementsOf l.Text.Text |> List.map escaped |> String.concat "|"))
        | _ -> None)
      yield! stringGroups raw |> List.indexed |> List.collect (fun (g, node) ->
        indents |> List.map (fun indent ->
            let shown =
                match literalChain indent node with
                | Some lines -> lines |> List.map (fun l -> $"{l.Indent}:{escaped l.Text}") |> String.concat "|"
                | None -> "-"
            key + $"chain.{g}.{indent}\t" + shown))
      yield key + "glued\t" + (gluedWords raw |> List.map (List.length >> string) |> String.concat ",")
      yield key + "lexemes\t" + string (List.length (lexemesOfNodes raw)) ]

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
let lexedFiles = ResizeArray<string> ()
let rows =
    files
    |> List.collect (fun file ->
        let rel = Path.GetRelativePath(root, file).Replace('\\', '/')
        try
            let source = FormatterLexed.lexText file (FormatterCli.editionOf file) (File.ReadAllText file)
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
let count (prefix : string) = rows |> List.filter (fun r -> (r.Split('\t').[2]).StartsWith prefix) |> List.length
let split = rows |> List.filter (fun r -> (r.Split('\t').[2]).StartsWith "chain." && not (r.EndsWith "\t-")) |> List.length
printfn "literals files %d lexed %d rows %d elements %d chains %d split %d glued %d lex-errors %d" files.Length lexedFiles.Count rows.Length (count "elements.") (count "chain.") split (count "glued") failures
