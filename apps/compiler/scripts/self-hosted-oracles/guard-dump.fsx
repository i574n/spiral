open System.IO
open Spiral.spiral_compiler
open Spiral.spiral_compiler.FormatterLexed
open Spiral.spiral_compiler.FormatterParsed
open Spiral.spiral_compiler.FormatterCheck
open Spiral.spiral_compiler.FormatterConvert

let args = fsi.CommandLineArgs |> Array.skip 1
let outPath = args.[0]
let files = args |> Array.skip 1 |> Array.collect (fun p -> if p.StartsWith "@" then File.ReadAllLines (p.Substring 1) else [| p |]) |> Array.filter (fun l -> l <> "")
let escaped (s : string) = s.Replace("\\", "\\\\").Replace("\t", "\\t").Replace("|", "\\p")
let conversionText c =
    match c with
    | Unchanged -> "="
    | Converted t -> "C:" + escaped t
    | Rejected t -> "R:" + escaped t
let agreementText a =
    match a with
    | SameParse -> "same"
    | ParseDiffers n -> "differs:" + string n
    | OriginalHasErrors -> "errors"
let rows = ResizeArray<string> ()
for index, file in Array.indexed files do
    let text = File.ReadAllText file
    try
        let edition = FormatterCli.editionOf file
        let source = lexText file edition text
        let over = overflows source |> Array.map (fun o -> o.Line, string o.Width + ":" + constructName o.Construct) |> dict
        let original = joinLines (source.SourceLines |> Array.map render)
        let symbols = ResizeArray<string> ()
        let words = ResizeArray<string> ()
        let mutable symbolsN = 0
        let mutable wordsN = 0
        for line in source.SourceLines do
            let s = convertLine Symbols line
            let w = convertLine Words line
            let o = match over.TryGetValue line.Number with | true, t -> t | _ -> "-"
            let st = conversionText s
            let wt = conversionText w
            if not (o = "-" && st = "=" && wt = "=") then rows.Add (sprintf "%d\t%d\t%s\t%s\t%s" index line.Number o st wt)
            symbols.Add (match s with Converted t -> t | _ -> render line)
            words.Add (match w with Converted t -> t | _ -> render line)
            match s with
            | Converted _ -> symbolsN <- symbolsN + 1
            | _ -> ()
            match w with
            | Converted _ -> wordsN <- wordsN + 1
            | _ -> ()
        let verdict n (texts : ResizeArray<string>) = if n = 0 then "same" else agreementText (compareParses edition source.FileUnit original (joinLines (texts.ToArray ())))
        rows.Add (sprintf "%d\tP\t%s\t%s" index (verdict symbolsN symbols) (verdict wordsN words))
    with error -> rows.Add (string index + "\t-1\tEXCEPTION " + error.Message.Replace("\n", " "))
File.WriteAllText (outPath, String.concat "\n" rows + "\n")
printfn "files %d rows %d" files.Length rows.Count
