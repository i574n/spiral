open System
open System.IO
open Hopac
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

let emptyState : SupervisorState =
    { packages = Map.empty; modules = Map.empty
      packages_infer = {ok = Map.empty; error = Map.empty}
      packages_prepass = {ok = Map.empty; error = Map.empty}
      graph = mirrored_graph_empty; package_ids = Map.empty, Map.empty }

Scheduler.Global.setCreate { Scheduler.Create.Def with MaxStackSize = Some (256 <<< 20) }

let defaultEnv = startupParse [|"--port"; "0"|]
let prelude = package_env_default defaultEnv

let tcOf (state : SupervisorState) (dir : string) =
    match Map.tryFind dir (fst state.package_ids) with
    | Some pid -> Map.tryFind pid state.packages_infer.ok
    | None -> None

let envOf (state : SupervisorState) (dir : string) = tcOf state dir |> Option.map (fun tc -> snd (Hopac.run tc.result))

let depsEnvOf (state : SupervisorState) (dir : string) = tcOf state dir |> Option.map (fun tc -> snd (Hopac.run tc.packages.result))

let same (a : obj) (b : obj) = obj.ReferenceEquals(a, b)

let rowsOf (root : string) =
    let dir = Path.GetFullPath root |> Lib.SpiralFileSystem.standardize_path
    let key = shown dir
    let row field value = $"{key}\t{field}\t{value}"
    let state = snd (proj_open defaultEnv emptyState (dir, None))
    match envOf state dir, depsEnvOf state dir, Map.tryFind dir state.packages with
    | Some env, Some depsEnv, Some loaded ->
            let schema = loaded.schema
            let deps =
                schema.packages
                |> List.map (fun p -> p.name, (snd p.dir |> Lib.SpiralFileSystem.standardize_path))
                |> List.map (fun (name, d) -> name, d, envOf state d)
            let latestFirst = List.rev deps
            let providerOf (pick : PackageEnv -> obj option) (name : string) (value : obj) =
                match pick env, pick prelude with
                | Some _, _ -> "own files"
                | None, Some _ -> "prelude"
                | _ ->
                    let viaDep =
                        latestFirst |> List.tryPick (fun (depName, d, depEnv) ->
                            match depName, depEnv with
                            | Some n, _ when n = name -> Some $"package {n} ({shown d}) qualified"
                            | None, Some e -> (match pick e with Some v when same v value -> Some $"include {shown d}" | _ -> None)
                            | _ -> None)
                    defaultArg viaDep "own files"
            [ yield row "status" "ok"
              yield! deps |> List.mapi (fun i (n, d, e) -> row $"dep.{i}" $"""{defaultArg n "-"}|{shown d}|loaded={e.IsSome}""")
              let termKeys = Seq.append (env.term |> Map.toSeq |> Seq.map fst) (depsEnv.term |> Map.toSeq |> Seq.map fst) |> Seq.distinct |> Seq.sort
              for k in termKeys do
                  let name = TermNameIdOps.text k
                  let value = match Map.tryFind k env.term with Some v -> box v | None -> box depsEnv.term.[k]
                  yield row $"term.{name}" (providerOf (fun e -> Map.tryFind k e.term |> Option.map box) name value)
              let tyKeys = Seq.append (env.ty |> Map.toSeq |> Seq.map fst) (depsEnv.ty |> Map.toSeq |> Seq.map fst) |> Seq.distinct |> Seq.sort
              for k in tyKeys do
                  let name = TypeNameIdOps.text k
                  let value = match Map.tryFind k env.ty with Some v -> box v | None -> box depsEnv.ty.[k]
                  yield row $"ty.{name}" (providerOf (fun e -> Map.tryFind k e.ty |> Option.map box) name value) ]
    | None, _, _ | _, None, _ -> [ row "status" (if state.packages_infer.error.IsEmpty then "not-loaded" else "infer-error") ]
    | _, _, None -> [ row "status" "no-package" ]

let rows =
    let result = ref []
    let worker = Threading.Thread((fun () -> result.Value <- roots |> List.collect rowsOf), 1 <<< 30)
    worker.Start()
    worker.Join()
    result.Value
File.WriteAllLines(out, rows)
printfn "shadow oracle roots %d rows %d term %d ty %d" roots.Length rows.Length (rows |> List.filter (fun r -> r.Contains "\tterm.") |> List.length) (rows |> List.filter (fun r -> r.Contains "\tty.") |> List.length)
