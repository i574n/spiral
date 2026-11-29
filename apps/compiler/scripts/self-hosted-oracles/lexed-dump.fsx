open System.IO
open Spiral.spiral_compiler
open Spiral.spiral_compiler.FormatterLexed

let args = fsi.CommandLineArgs |> Array.skip 1
let outPath = args.[0]
let files = args |> Array.skip 1 |> Array.collect (fun p -> if p.StartsWith "@" then File.ReadAllLines (p.Substring 1) else [| p |]) |> Array.filter (fun l -> l <> "")
let escaped (s : string) = s.Replace("\\", "\\\\").Replace("\t", "\\t").Replace("|", "\\p")
let gapCode gap = match gap with Whitespace n -> "w" + string n | Embedded v -> "e" + escaped v.Text
let causeText cause = match cause with InComment -> "comment" | InString -> "string" | InMacro -> "macro" | Unlexable -> "unlexable"
let rows = ResizeArray<string> ()
for index, file in Array.indexed files do
    let text = File.ReadAllText file
    let edition = FormatterCli.editionOf file
    try
        let source = lexText file edition text
        for line in source.SourceLines do
            let shape =
                match line.Shape with
                | Blank -> "blank"
                | Opaque (_, cause) -> "opaque\t" + causeText cause
                | Remark _ -> "remark"
                | Code (indent, lexemes, tail) ->
                    let parts = lexemes |> Array.map (fun x -> gapCode x.Before + "|" + escaped x.Text.Text + (if x.InsideMacro then "*" else ""))
                    "code\t" + string indent + "\t" + String.concat "|" parts + "\t" + escaped tail.Text
            rows.Add (string index + "\t" + string line.Number + "\t" + shape)
    with error -> rows.Add (string index + "\t-1\tEXCEPTION " + error.Message.Replace("\n", " "))
File.WriteAllText (outPath, String.concat "\n" rows + "\n")
printfn "files %d rows %d" files.Length rows.Count
