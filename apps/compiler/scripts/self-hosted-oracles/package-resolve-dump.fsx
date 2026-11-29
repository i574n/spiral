open System
open System.IO
open Spiral.spiral_compiler

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let extra = match Environment.GetEnvironmentVariable "ORACLE_EXTRA" with null | "" -> [] | x -> x.Split(';', StringSplitOptions.RemoveEmptyEntries) |> List.ofArray
let compilerDir =
    match Environment.GetEnvironmentVariable "SPIRAL_COMPILER_PACKAGE_DIR" with
    | null | "" -> None
    | x -> Some (Path.GetFullPath x |> Lib.SpiralFileSystem.standardize_path)
let rootStd = root |> Lib.SpiralFileSystem.standardize_path

let shown (dir : string) =
    let d = dir |> Lib.SpiralFileSystem.standardize_path
    let under (prefix : string) = d.Length >= prefix.Length && d.Substring(0, prefix.Length).Equals(prefix, StringComparison.OrdinalIgnoreCase)
    let tail (prefix : string) = d.Substring(prefix.Length).TrimStart('/', '\\').Replace('\\', '/')
    match compilerDir with
    | Some c when under c -> "<compiler>/" + tail c
    | _ when under rootStd -> (match tail rootStd with "" -> "." | x -> x)
    | _ -> d.Replace('\\', '/')

let rec moduleRows (xs : FileHierarchy list) =
    xs |> List.collect (function
        | FileHierarchy.Directory (_, (_, path), _, children) -> $"dir {shown path}" :: moduleRows children
        | FileHierarchy.File (_, (_, path), name) -> [ $"""file {shown path}|{defaultArg name "-"}""" ])

let schemaAt (pdir : string) =
    let manifest = spiproj_suffix pdir
    if Directory.Exists pdir && File.Exists manifest then Some (schema (pdir, File.ReadAllText manifest)) else None

let closure (pdir : string) =
    let seen = Collections.Generic.HashSet<string>(StringComparer.Ordinal)
    let queue = Collections.Generic.Queue<string>()
    let rows = Collections.Generic.List<string>()
    let visit (dir : string) =
        let d = dir |> Lib.SpiralFileSystem.standardize_path
        if seen.Add d then queue.Enqueue d
    visit pdir
    while queue.Count > 0 do
        let d = queue.Dequeue()
        match schemaAt d with
        | Some (Ok s) ->
            rows.Add $"{shown d}|ok|modules={List.length (moduleRows s.modules)}"
            s.packages |> List.iter (fun p -> visit (snd p.dir))
        | Some (Error _) -> rows.Add $"{shown d}|error"
        | None -> rows.Add $"{shown d}|missing"
    List.ofSeq rows

let packageRow (p : SchemaPackages) =
    let dir = snd p.dir
    $"""{defaultArg p.name "-"}|{shown dir}|exists={Directory.Exists dir}"""

let rowsOf (key : string) (manifest : string) =
    let row field value = $"{key}\t{field}\t{value}"
    let pdir = Path.GetDirectoryName manifest
    [ match schema (pdir, File.ReadAllText manifest) with
      | Ok s ->
          yield row "status" "ok"
          yield row "moduleDir" (shown (snd s.moduleDir))
          yield row "packageDir" (shown (snd s.packageDir))
          yield! s.packages |> List.mapi (fun i p -> row $"package.{i}" (packageRow p))
          yield! s.link |> List.mapi (fun i p -> row $"link.{i}" (packageRow p))
          yield! moduleRows s.modules |> List.mapi (fun i m -> row $"module.{i}" m)
          yield! closure pdir |> List.mapi (fun i c -> row $"closure.{i}" c)
      | Error errors ->
          yield row "status" "error"
          yield! errors |> List.mapi (fun i (_, message) -> row $"error.{i}" (message.Replace('\n', ' ').Replace('\t', ' '))) ]

let skip (path : string) =
    let p = path.Replace('\\', '/')
    p.Contains "/node_modules/" || p.Contains "/.git/" || p.Contains "/bin/" || p.Contains "/obj/" || p.Contains "/target/"

let manifests =
    [ "spiral.toml"; "package.spiproj" ]
    |> List.collect (fun name -> Directory.EnumerateFiles(root, name, SearchOption.AllDirectories) |> List.ofSeq)
    |> List.filter (skip >> not)
    |> List.filter (fun m -> not (Path.GetFileName m = "package.spiproj" && File.Exists (Path.Combine(Path.GetDirectoryName m, "spiral.toml"))))
    |> List.sort

let keyed = (manifests |> List.map (fun m -> Path.GetRelativePath(root, m).Replace('\\', '/'), m)) @ (extra |> List.map (fun m -> "extra:" + Path.GetFileName(Path.GetDirectoryName m), m))
let rows = keyed |> List.collect (fun (key, m) -> rowsOf key m)
File.WriteAllLines(out, rows)
printfn "oracle manifests %d extra %d rows %d closures %d" manifests.Length extra.Length rows.Length (rows |> List.filter (fun r -> r.Contains "\tclosure.") |> List.length)
