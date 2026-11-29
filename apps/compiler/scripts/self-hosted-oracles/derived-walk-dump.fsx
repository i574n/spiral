open System
open System.IO

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let listOut = Environment.GetEnvironmentVariable "ORACLE_LIST_OUT"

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
        id, (id.Substring (id.LastIndexOf '/' + 1), extension = ".spir", relative))
    |> Map.ofList

let skip (path : string) =
    let p = path.Replace('\\', '/')
    p.Contains "/node_modules/" || p.Contains "/.git/" || p.Contains "/bin/" || p.Contains "/obj/" || p.Contains "/target/"

let manifests =
    [ "spiral.toml"; "package.spiproj" ]
    |> List.collect (fun name -> Directory.EnumerateFiles(root, name, SearchOption.AllDirectories) |> List.ofSeq)
    |> List.filter (skip >> not)
    |> List.sort

let rowsOf (manifest : string) =
    let rel = Path.GetRelativePath(root, manifest).Replace('\\', '/')
    let ms = modulesOf (Path.GetDirectoryName manifest) |> Map.toList
    [ yield $"{rel}\tcount\t{ms.Length}"
      yield! ms |> List.mapi (fun i (id, (leaf, real, relative)) -> $"{rel}\twalk.{i}\t{id}|{leaf}|{real}|{relative}") ]

let rows = manifests |> List.collect rowsOf
File.WriteAllLines(out, rows)
File.WriteAllLines(listOut, manifests |> List.map (fun m -> Path.GetRelativePath(root, m).Replace('\\', '/')))
printfn "oracle manifests %d rows %d" manifests.Length rows.Length
