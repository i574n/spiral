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

let escaped (text : string) = text.Replace("\\", "\\\\").Replace("\"", "\\\"").Replace("\n", "\\n").Replace("\r", "\\r").Replace("\t", "\\t")


let rec filesOf (tc : ProjStateTC) node acc =
    match node with
    | ProjFilesTree.File(mid, path, _) ->
        let slot = if mid < tc.files.uids_file.Length then tc.files.uids_file.[mid] else Unchecked.defaultof<_>
        if isNull (box slot) || isNull (box (fst slot)) then acc else (path, fst slot) :: acc
    | ProjFilesTree.Directory(_, _, l) -> List.foldBack (filesOf tc) l acc

type Shape =
    | Leaf of string
    | Node of string * string * string * (string * obj)[]

let printed (e : obj) =
    let cut = ref false
    let flags = System.Reflection.BindingFlags.Public ||| System.Reflection.BindingFlags.NonPublic
    let shapeOf (o : obj) : Shape =
        match o with
        | null -> Leaf "null"
        | :? string as s -> let s = (if workspace <> "" then s.Replace(workspace, "<ws>", StringComparison.OrdinalIgnoreCase) else s) in Leaf ("\"" + escaped s + "\"")
        | :? char as c -> Leaf ("c\"" + escaped (string c) + "\"")
        | _ ->
            let t = o.GetType()
            let seqOf (xs : Collections.IEnumerable) = xs |> Seq.cast<obj> |> Seq.map (fun x -> "", x) |> Array.ofSeq
            if t.IsGenericType && t.GetGenericTypeDefinition() = typedefof<list<_>> then Node("[", "; ", "]", seqOf (o :?> Collections.IEnumerable))
            elif t.IsGenericType && t.GetGenericTypeDefinition() = typedefof<Map<_, _>> then Node("map [", "; ", "]", seqOf (o :?> Collections.IEnumerable))
            elif t.IsGenericType && t.GetGenericTypeDefinition() = typedefof<Set<_>> then Node("set [", "; ", "]", seqOf (o :?> Collections.IEnumerable))
            elif t.IsArray then Node("[|", "; ", "|]", seqOf (o :?> Collections.IEnumerable))
            elif Microsoft.FSharp.Reflection.FSharpType.IsUnion(t, flags) then
                let case, fields = Microsoft.FSharp.Reflection.FSharpValue.GetUnionFields(o, t, flags)
                if fields.Length = 0 then Leaf case.Name else Node(case.Name + " (", ", ", ")", fields |> Array.map (fun x -> "", x))
            elif Microsoft.FSharp.Reflection.FSharpType.IsRecord(t, flags) then
                Node("{ ", "; ", " }", Microsoft.FSharp.Reflection.FSharpType.GetRecordFields(t, flags) |> Array.map (fun p -> p.Name + " = ", p.GetValue o))
            elif Microsoft.FSharp.Reflection.FSharpType.IsTuple t then Node("(", ", ", ")", Microsoft.FSharp.Reflection.FSharpValue.GetTupleFields o |> Array.map (fun x -> "", x))
            elif t.IsGenericType && t.GetGenericTypeDefinition() = typedefof<Collections.Generic.KeyValuePair<_, _>> then
                Node("", " -> ", "", [| "", t.GetProperty("Key").GetValue o; "", t.GetProperty("Value").GetValue o |])
            else Leaf (string o)
    let intern = Collections.Generic.Dictionary<string, int>(StringComparer.Ordinal)
    let leafText = Collections.Generic.Dictionary<int, string>()
    let nodeOf = Collections.Generic.Dictionary<int, string * string * string * (string * int)[]>()
    let byRef = Collections.Generic.Dictionary<obj, int>(HashIdentity.Reference)
    let open' = Collections.Generic.Dictionary<obj, int>(HashIdentity.Reference)
    let idOf (key : string) = match intern.TryGetValue key with | true, i -> i, false | _ -> let i = intern.Count in intern.[key] <- i; i, true
    let rec sid (o : obj) : int =
        let isRef = not (isNull o) && not (o.GetType().IsValueType) && not (o :? string)
        match (if isRef then byRef.TryGetValue o else (false, 0)) with
        | true, i -> i
        | _ when isRef && open'.ContainsKey o -> (let text = "^" + string (open'.Count - open'.[o]) in let i, _ = idOf ("L" + text) in leafText.[i] <- text; i)
        | _ ->
            if isRef then open'.[o] <- open'.Count
            let i =
                match shapeOf o with
                | Leaf text -> let i, fresh = idOf ("L" + text) in (if fresh then leafText.[i] <- text); i
                | Node(pre, sep, post, items) ->
                    let kids = items |> Array.map (fun (label, x) -> label, sid x)
                    let key = "N" + pre + "\u0001" + sep + "\u0001" + post + "\u0001" + String.Join("\u0002", kids |> Array.map (fun (label, k) -> label + "\u0003" + string k))
                    let i, fresh = idOf key
                    if fresh then nodeOf.[i] <- (pre, sep, post, kids)
                    i
            if isRef then (open'.Remove o |> ignore; byRef.[o] <- i)
            i
    let root = sid e
    let edges = Collections.Generic.Dictionary<int, int>()
    let seen = Collections.Generic.HashSet<int>()
    let rec count (i : int) =
        if seen.Add i then
            match nodeOf.TryGetValue i with
            | true, (_, _, _, kids) -> for (_, k) in kids do (edges.[k] <- (match edges.TryGetValue k with | true, n -> n + 1 | _ -> 1)); count k
            | _ -> ()
    count root
    let shared (i : int) = nodeOf.ContainsKey i && (match edges.TryGetValue i with | true, n -> n > 1 | _ -> false)
    let number = Collections.Generic.Dictionary<int, int>()
    let sb = Text.StringBuilder()
    let rec emit (i : int) =
        match number.TryGetValue i with
        | true, k -> sb.Append('#').Append(k) |> ignore
        | _ ->
            match nodeOf.TryGetValue i with
            | true, (pre, sep, post, kids) ->
                if shared i then (let k = number.Count + 1 in number.[i] <- k; sb.Append('#').Append(k).Append('=') |> ignore)
                let wrapped = shared i && pre = "" && sep = " -> "
                if wrapped then sb.Append('(') |> ignore
                sb.Append(pre) |> ignore
                kids |> Array.iteri (fun n (label, k) -> (if n > 0 then sb.Append(sep) |> ignore); sb.Append(label) |> ignore; emit k)
                sb.Append(post) |> ignore
                if wrapped then sb.Append(')') |> ignore
            | _ -> sb.Append(leafText.[i]) |> ignore
    emit root
    let text = flat (sb.ToString())
    text, cut.Value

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
        let clock = Diagnostics.Stopwatch.StartNew()
        try
            let rows = rowsOf root
            eprintfn "root-time %s seconds %.1f rows %d" (shown (Path.GetFullPath root |> Lib.SpiralFileSystem.standardize_path)) clock.Elapsed.TotalSeconds rows.Length
            rows
        with ex ->
            let first = (ex.GetBaseException().Message.Split('\n')).[0].Trim()
            [ $"{shown (Path.GetFullPath root |> Lib.SpiralFileSystem.standardize_path)}\tstatus\terror {first}" ]
    let worker = Threading.Thread((fun () -> result.Value <- roots |> List.collect guarded), 1 <<< 30)
    worker.Start()
    worker.Join()
    result.Value
File.WriteAllLines(out, rows)
printfn "prepass oracle roots %d errors %d rows %d terms %d truncated %d" roots.Length (rows |> List.filter (fun r -> r.Contains "\tstatus\terror ") |> List.length) rows.Length (rows |> List.filter (fun r -> r.Contains "\tterm.") |> List.length) (rows |> List.filter (fun r -> r.Contains "\tTRUNCATED ") |> List.length)
