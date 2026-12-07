open System
open System.IO
open Spiral.spiral_compiler

let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let roots = (Environment.GetEnvironmentVariable "ORACLE_ROOTS").Split(';', StringSplitOptions.RemoveEmptyEntries) |> List.ofArray
let workspace = match Environment.GetEnvironmentVariable "ORACLE_ROOT" with null | "" -> "" | x -> Path.GetFullPath x |> Lib.SpiralFileSystem.standardize_path
let compilerDir =
    match Environment.GetEnvironmentVariable "SPIRAL_COMPILER_PACKAGE_DIR" with
    | null | "" -> None
    | x -> Some (Path.GetFullPath x |> Lib.SpiralFileSystem.standardize_path)

let shown (dir : string) =
    let d = dir |> Lib.SpiralFileSystem.standardize_path
    let under (prefix : string) = prefix <> "" && d.Length >= prefix.Length && d.Substring(0, prefix.Length).Equals(prefix, StringComparison.OrdinalIgnoreCase)
    let tail (prefix : string) = d.Substring(prefix.Length).TrimStart('/', '\\').Replace('\\', '/')
    match compilerDir with
    | Some c when under c -> "<compiler>/" + tail c
    | _ when under workspace -> (match tail workspace with "" -> "." | x -> x)
    | _ -> d.Replace('\\', '/')

let schemaAt (pdir : string) =
    let manifest = spiproj_suffix pdir
    if Directory.Exists pdir && File.Exists manifest then Some (schema (pdir, File.ReadAllText manifest)) else None

let graphOf (root : string) =
    let seen = Collections.Generic.HashSet<string>(StringComparer.Ordinal)
    let queue = Collections.Generic.Queue<string>()
    let visit (dir : string) = if seen.Add dir then queue.Enqueue dir
    visit root
    let mutable g = mirrored_graph_empty
    while queue.Count > 0 do
        let d = queue.Dequeue()
        match schemaAt d with
        | Some (Ok s) ->
            let deps = s.packages |> List.map (fun p -> snd p.dir)
            deps |> List.iter visit
            g <- links_replace g (GraphPathIdOps.create d) (deps |> List.map GraphPathIdOps.create)
        | _ -> g <- links_remove g (GraphPathIdOps.create d)
    g

let rowsOf (rootArg : string) =
    let root = Path.GetFullPath rootArg |> Lib.SpiralFileSystem.standardize_path
    let key = shown root
    let g = graphOf root
    let order, _ = topological_sort' (fst g) [GraphPathIdOps.create root]
    let _, circular = circular_nodes g [root]
    [ yield! order.ToArray() |> Array.mapi (fun i d -> $"{key}\torder.{i}\t{shown (GraphPathIdOps.text d)}")
      yield! circular |> Seq.map (fun kv -> kv.Key |> SchemaPathIdOps.text |> shown, kv.Value) |> Seq.sortBy fst |> Seq.map (fun (d, c) -> $"{key}\tcircular\t{d}|{c}") ]

let rows = roots |> List.collect rowsOf
File.WriteAllLines(out, rows)
printfn "order oracle roots %d rows %d circular %d" roots.Length rows.Length (rows |> List.filter (fun r -> r.Contains "\tcircular\t") |> List.length)
