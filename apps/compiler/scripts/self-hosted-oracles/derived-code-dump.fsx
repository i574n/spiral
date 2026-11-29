open System
open System.IO

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let listIn = Environment.GetEnvironmentVariable "ORACLE_LIST_IN"

let skipped = set [ "target"; "node_modules"; "deps"; "bin"; "obj"; "_build"; "build"; ".git"; ".history" ]
let rec moduleFiles (dir : string) : string list =
    let own = Directory.GetFiles dir |> Array.filter (fun f -> f.EndsWith ".spi" || f.EndsWith ".spir") |> Array.sort |> List.ofArray
    let nested =
        Directory.GetDirectories dir |> Array.sort |> List.ofArray |> List.collect (fun d ->
            let info = DirectoryInfo d
            if skipped.Contains info.Name || info.Attributes.HasFlag FileAttributes.ReparsePoint
               || File.Exists (Path.Combine (d, "spiral.toml")) || File.Exists (Path.Combine (d, "package.spiproj")) then []
            else moduleFiles d)
    own @ nested

let modulesOf (moduleRoot : string) =
    let root = (Path.GetFullPath moduleRoot).TrimEnd ('\\', '/')
    moduleFiles root |> List.map (fun file ->
        let relative = file.Substring(root.Length + 1).Replace ('\\', '/')
        let extension = Path.GetExtension file
        let id = relative.Substring (0, relative.Length - extension.Length)
        id, (id.Substring (id.LastIndexOf '/' + 1), extension = ".spir", file))
    |> Map.ofList

let codeText (file : string) =
    let kept = ResizeArray<string> ()
    let mutable inTest = false
    let mutable closing : string option = None

    let strip (line : string) =
        let c = System.Text.RegularExpressions.Regex.Replace (line, @"(?<![\w'])'(?:\\.|[^'\\])'", "")
        let c = System.Text.RegularExpressions.Regex.Replace (c, @"\$'[^']*'", "")
        let c = System.Text.RegularExpressions.Regex.Replace (c, "\\$\"(?:[^\"\\\\]|\\\\.)*\"", "")
        let c = System.Text.RegularExpressions.Regex.Replace (c, "\"(?:[^\"\\\\]|\\\\.)*\"", "")
        let cut = c.IndexOf "//"
        if cut >= 0 then c.Substring (0, cut) else c
    for line in File.ReadAllLines file do
        if closing.IsNone && System.Text.RegularExpressions.Regex.IsMatch (line, @"^(test|:#) ") then inTest <- true
        else
            if closing.IsNone && line.Length > 0 && not (Char.IsWhiteSpace line.[0]) then inTest <- false
            if not inTest && (closing.IsSome || not (line.TrimStart().StartsWith "//")) then
                let rest =
                    match closing with
                    | Some close ->
                        match line.IndexOf (close : string) with
                        | -1 -> None
                        | k ->
                            closing <- None
                            Some (line.Substring (k + close.Length))
                    | None -> Some line
                match rest with
                | None -> ()
                | Some rest ->
                    let triple = rest.IndexOf "\"\"\""
                    let triples = (rest.Length - rest.Replace("\"\"\"", "").Length) / 3
                    if triple >= 0 && triples % 2 = 1 then
                        closing <- Some "\"\"\""
                        kept.Add (strip (rest.Substring (0, triple)))
                    else
                        let c = strip rest
                        let continued = rest.TrimEnd().EndsWith "\\"
                        let macro = c.IndexOf "$'"
                        let text = c.IndexOf '"'
                        if continued && macro >= 0 && (text < 0 || macro < text) then
                            closing <- Some "'"
                            kept.Add (c.Substring (0, macro))
                        elif continued && text >= 0 then
                            closing <- Some "\""
                            kept.Add (c.Substring (0, text))
                        else kept.Add c
    String.concat "\n" kept

let rolling (text : string) =
    let bytes = Text.Encoding.UTF8.GetBytes text
    let mutable h = 0L
    for b in bytes do h <- (h * 1000003L + int64 b + 1L) % 2147483647L
    $"{h}|{bytes.Length}"
let digest (text : string) = rolling text


let rows =
    File.ReadAllLines listIn
    |> Array.filter (fun x -> x <> "")
    |> Array.toList
    |> List.collect (fun rel ->
        let dir = Path.GetDirectoryName (Path.Combine (root, rel))
        modulesOf dir |> Map.toList |> List.map (fun (id, (_, _, file)) -> $"{rel}\tcode.{id}\t{digest (codeText file)}"))
File.WriteAllLines(out, rows)
printfn "oracle code rows %d" rows.Length
