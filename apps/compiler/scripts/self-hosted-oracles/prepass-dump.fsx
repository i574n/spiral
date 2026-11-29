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


let rec filesOf (tc : ProjStateTC) node acc =
    match node with
    | ProjFilesTree.File(mid, path, _) ->
        let slot = if mid < tc.files.uids_file.Length then tc.files.uids_file.[mid] else Unchecked.defaultof<_>
        if isNull (box slot) || isNull (box (fst slot)) then acc else (path, fst slot) :: acc
    | ProjFilesTree.Directory(_, _, l) -> List.foldBack (filesOf tc) l acc

let printed (e : obj) =
    let text = flat (sprintf "%A" e)
    text, text.Contains "..."

let rowsOf (root : string) =
    let dir = Path.GetFullPath root |> Lib.SpiralFileSystem.standardize_path
    let key = shown dir
    let row field value = $"{key}\t{field}\t{value}"
    let opened = snd (proj_open defaultEnv emptyState (dir, None))
    let order, dirty = topological_sort' (fst opened.graph) [dir]
    let state = { opened with packages_prepass = wdiff_projenvr_prepass defaultEnv (fst opened.package_ids) opened.packages opened.packages_infer.ok opened.packages_prepass (dirty, order.ToArray()) }
    match Map.tryFind dir (fst state.package_ids) |> Option.bind (fun pid -> Map.tryFind pid state.packages_prepass.ok) with
    | None -> [ row "status" (if state.packages_prepass.error.IsEmpty then "not-loaded" else "prepass-error") ]
    | Some tc ->
        let env = Hopac.run tc.result
        [ yield row "status" "ok"
          for KeyValue(k, e) in env.term do
              let text, truncated = printed (box e)
              yield row $"term.{TermNameIdOps.text k}" (if truncated then "TRUNCATED " + text else text) ]

let rows =
    let result = ref []
    let guarded (root : string) =
        try rowsOf root
        with ex ->
            let first = (ex.GetBaseException().Message.Split('\n')).[0].Trim()
            [ $"{shown (Path.GetFullPath root |> Lib.SpiralFileSystem.standardize_path)}\tstatus\terror {first}" ]
    let worker = Threading.Thread((fun () -> result.Value <- roots |> List.collect guarded), 1 <<< 30)
    worker.Start()
    worker.Join()
    result.Value
File.WriteAllLines(out, rows)
printfn "prepass oracle roots %d errors %d rows %d terms %d truncated %d" roots.Length (rows |> List.filter (fun r -> r.Contains "\tstatus\terror ") |> List.length) rows.Length (rows |> List.filter (fun r -> r.Contains "\tterm.") |> List.length) (rows |> List.filter (fun r -> r.Contains "\tTRUNCATED ") |> List.length)