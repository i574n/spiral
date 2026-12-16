open System
open System.IO
open Hopac
open Hopac.Stream
open Spiral.spiral_compiler

let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let roots = (Environment.GetEnvironmentVariable "ORACLE_ROOTS").Split(';', StringSplitOptions.RemoveEmptyEntries) |> List.ofArray
let workspace = match Environment.GetEnvironmentVariable "ORACLE_ROOT" with null | "" -> "" | x -> Path.GetFullPath x |> Lib.SpiralFileSystem.standardize_path

let shown (path : string) =
    let d = path |> Lib.SpiralFileSystem.standardize_path
    if workspace <> "" && d.StartsWith(workspace, StringComparison.OrdinalIgnoreCase) then d.Substring(workspace.Length).TrimStart('/') else d

Scheduler.Global.setCreate { Scheduler.Create.Def with MaxStackSize = Some (256 <<< 20) }

let emptyState : SupervisorState =
    { packages = Map.empty; modules = Map.empty
      packages_infer = {ok = Map.empty; error = Map.empty}
      packages_prepass = {ok = Map.empty; error = Map.empty}
      graph = mirrored_graph_empty; package_ids = Map.empty, Map.empty }

let defaultEnv = startupParse [|"--port"; "0"|]

let flat (text : string) = text.Replace('\n', ' ').Replace('\t', ' ').Replace('\r', ' ')

let rec availableErrors acc (stream : Stream<_>) =
    if Promise.Now.isFulfilled stream then
        match Promise.Now.get stream with
        | Cons((_, x : InferResult, _), next) -> availableErrors (acc @ x.errors) next
        | Nil -> acc
    else acc

let rec filesOf (tc : ProjStateTC) node acc =
    match node with
    | ProjFilesTree.File(mid, path, _) ->
        let slot = if mid < tc.files.uids_file.Length then tc.files.uids_file.[mid] else Unchecked.defaultof<_>
        if isNull (box slot) || isNull (box (fst slot)) then acc else (path, fst slot) :: acc
    | ProjFilesTree.Directory(_, _, l) -> List.foldBack (filesOf tc) l acc

let rowsOf (root : string) =
    let dir = Path.GetFullPath root |> Lib.SpiralFileSystem.standardize_path
    let key = shown dir
    let row field value = $"{key}\t{field}\t{value}"
    let state = snd (proj_open defaultEnv emptyState (dir, None))
    match Map.tryFind dir (fst state.package_ids) |> Option.bind (fun pid -> Map.tryFind pid state.packages_infer.ok) with
    | None -> [ row "status" (if state.packages_infer.error.IsEmpty then "not-loaded" else "infer-error") ]
    | Some tc ->
        let hasError, own = Hopac.run tc.result
        let top = package_to_file own
        [ yield row "status" (if hasError then "errors" else "ok")
          let rec emit (prefix : string) t =
              seq {
                  match t with
                  | TyModule members ->
                      for KeyValue(m, v) in members do
                          yield! emit $"{prefix}.{ModuleMemberNameIdOps.text m}" v
                  | _ -> yield row prefix (flat (show_t top t)) }
          for KeyValue(k, t) in own.term do
              yield! emit $"term.{TermNameIdOps.text k}" t
          for path, file in List.foldBack (filesOf tc) tc.files.files.tree [] do
              for (range, message) in availableErrors [] file.result do
                  let struct (a, _) = range
                  yield row $"error.{shown path}:{a.line + 1}:{a.character + 1}" (flat (message.Split('\n').[0])) ]

let rows =
    let result = ref []
    let worker = Threading.Thread((fun () -> result.Value <- roots |> List.collect rowsOf), 1 <<< 30)
    worker.Start()
    worker.Join()
    result.Value
File.WriteAllText(out, String.Join("\n", rows) + "\n")
printfn "inference oracle roots %d rows %d terms %d errors %d" roots.Length rows.Length (rows |> List.filter (fun r -> r.Contains "\tterm.") |> List.length) (rows |> List.filter (fun r -> r.Contains "\terror.") |> List.length)
