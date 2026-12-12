namespace Spiral

open System
open System.IO
open System.Text
open System.Text.RegularExpressions
open System.Security.Cryptography
open System.Net.Sockets
open System.Collections.Generic
open Microsoft.FSharp.Reflection
open Hopac
open Hopac.Infixes
open Hopac.Stream
open Lib
open spiral_compiler

module Program =
    let private unionCase name =
        FSharpType.GetUnionCases(typeof<SupervisorReq>)
        |> Array.find (fun c -> c.Name = name)

    let private anonymousRecord (recordType : Type) (values : (string * obj) list) =
        let valueMap = Dictionary<string,obj>(StringComparer.OrdinalIgnoreCase)
        for key, value in values do valueMap.[key] <- value
        let fields = FSharpType.GetRecordFields recordType
        let args = fields |> Array.map (fun field -> valueMap.[field.Name])
        FSharpValue.MakeRecord(recordType, args)

    let private fileOpenRequest uri code =
        let case = unionCase "FileOpen"
        let payloadType = case.GetFields().[0].PropertyType
        let payload = anonymousRecord payloadType ["uri", box uri; "spiText", box code]
        FSharpValue.MakeUnion(case, [|payload|]) :?> SupervisorReq

    let private fileChangeRequest uri from nearTo lines =
        let case = unionCase "FileChange"
        let payloadType = case.GetFields().[0].PropertyType
        let spiEditType = FSharpType.GetRecordFields(payloadType) |> Array.find (fun field -> field.Name = "spiEdit") |> fun field -> field.PropertyType
        let spiEdit = anonymousRecord spiEditType ["from", box from; "nearTo", box nearTo; "lines", box lines]
        let payload = anonymousRecord payloadType ["uri", box uri; "spiEdit", spiEdit]
        FSharpValue.MakeUnion(case, [|payload|]) :?> SupervisorReq

    let private projectFileOpenRequest uri text =
        let case = unionCase "ProjectFileOpen"
        let payloadType = case.GetFields().[0].PropertyType
        let payload = anonymousRecord payloadType ["uri", box uri; "spiprojText", box text]
        FSharpValue.MakeUnion(case, [|payload|]) :?> SupervisorReq

    let private openedProjects = HashSet<string>(StringComparer.OrdinalIgnoreCase)
    let private openOwningProject (supervisor : Ch<SupervisorReq>) (inputPath : string) =
        let rec find (directory : DirectoryInfo) =
            if isNull directory then None
            else
                let candidate = spiproj_suffix directory.FullName
                if File.Exists candidate then Some candidate else find directory.Parent
        let enabled = String.Equals(Environment.GetEnvironmentVariable "SPIRAL_HOST_OPEN_PROJECT", "1", StringComparison.Ordinal)
        match (if enabled then find (Directory.GetParent inputPath) else None) with
        | Some spiproj when openedProjects.Add spiproj ->
            let uri = spiproj |> SpiralFileSystem.normalize_path |> SpiralFileSystem.new_file_uri
            Hopac.run (supervisor *<+ projectFileOpenRequest uri (File.ReadAllText spiproj))
        | _ -> ()

    let private projectFileChangeRequest uri text =
        let case = unionCase "ProjectFileChange"
        let payloadType = case.GetFields().[0].PropertyType
        let payload = anonymousRecord payloadType ["uri", box uri; "spiprojText", box text]
        FSharpValue.MakeUnion(case, [|payload|]) :?> SupervisorReq

    let private fileDeleteRequest (uris : string []) =
        let case = unionCase "FileDelete"
        let payloadType = case.GetFields().[0].PropertyType
        let payload = anonymousRecord payloadType ["uris", box uris]
        FSharpValue.MakeUnion(case, [|payload|]) :?> SupervisorReq

    let private buildFileRequest uri backend (output : string) (result : IVar<string option>) =
        let case = unionCase "BuildFile"
        let payloadType = case.GetFields().[0].PropertyType
        let payload = anonymousRecord payloadType ["uri", box uri; "backend", box backend; "output", box output]
        FSharpValue.MakeUnion(case, [|payload; box result|]) :?> SupervisorReq

    let private declaredBinding (source : string) (binding : string) =
        source.Split([|"\r\n"; "\r"; "\n"|], StringSplitOptions.None)
        |> Array.exists (fun raw ->
            let line = raw.TrimStart()
            if not (line.StartsWith("let ", StringComparison.Ordinal)) then false
            else
                let rest = line.Substring(4)
                let stop = rest.IndexOfAny([|' '; '\t'; ':'; '='|])
                let name = if stop < 0 then rest else rest.Substring(0, stop)
                String.Equals(name, binding, StringComparison.Ordinal))

    let private validIdentifier (value : string) =
        if String.IsNullOrWhiteSpace value then false
        else
            let first = value.[0]
            (first = '_' || Char.IsAsciiLetter first)
            && value
               |> Seq.skip 1
               |> Seq.forall (fun ch -> ch = '_' || ch = '\'' || Char.IsAsciiLetterOrDigit ch)

    let private discoverEntryBinding (source : string) =
        let lines = source.Split([|"\r\n"; "\r"; "\n"|], StringSplitOptions.None)
        let candidate =
            lines
            |> Array.rev
            |> Array.tryPick (fun raw ->
                let value = raw.Trim().TrimEnd(';').Trim()
                if String.IsNullOrWhiteSpace value || value.StartsWith("//") || value.StartsWith("#") then None
                else Some value)
        match candidate with
        | Some value when validIdentifier value && declaredBinding source value -> value
        | Some _ -> "(expression)"
        | None -> failwith "generated F# has no terminal expression"

    let private writeEntryManifest outputPath entryBinding generatedBytes revisionMode backend =
        if String.Equals(Environment.GetEnvironmentVariable "SPIRAL_WRITE_ENTRY_MANIFEST", "1", StringComparison.Ordinal) then
            let manifestPath = outputPath + ".spiral-entry"
            let text =
                $"schema=3\nentry_binding={entryBinding}\nbackend={backend}\nserver_pid={Environment.ProcessId}\ngenerated_bytes={generatedBytes}\nrevision_mode={revisionMode}\n"
            File.WriteAllText(manifestPath, text)

    let private traceDiagnostics =
        String.Equals(Environment.GetEnvironmentVariable "SPIRAL_HOST_TRACE_DIAGNOSTICS", "1", StringComparison.Ordinal)

    let private fatalGraceMs =
        match Int32.TryParse(Environment.GetEnvironmentVariable "SPIRAL_HOST_FATAL_GRACE_MS") with
        | true, value when value >= 0 -> value
        | _ -> 750

    let private fatalAfterTypeErrorsMs =
        match Int32.TryParse(Environment.GetEnvironmentVariable "SPIRAL_HOST_FATAL_AFTER_TYPE_ERRORS_MS") with
        | true, value when value >= 0 -> value
        | _ -> 5000

    let private normalizeUri (uri : string) =
        Uri.UnescapeDataString(uri).Replace('\\', '/').TrimEnd('/')

    let private sameUri (a : string) (b : string) =
        String.Equals(normalizeUri a, normalizeUri b, StringComparison.OrdinalIgnoreCase)

    let private renderTracedError (message : string) (trace : string list) =
        let message = "TracedError: " + (if isNull message then "" else message.TrimEnd())
        match trace with
        | [] -> message
        | frames ->
            let frames =
                frames
                |> List.map (fun (frame : string) -> "  " + (if isNull frame then "" else frame.TrimEnd().Replace("\n", "\n  ")))
                |> String.concat "\n"
            message + "\ntrace (innermost first):\n" + frames

    let private shown (errors : RString list) =
        errors |> List.map (fun ((a : VSCPos, b : VSCPos), message) -> ({|line = a.line; character = a.character|}, {|line = b.line; character = b.character|}), message)

    let private diagnosticFor uri = function
        | TypeErrors x when sameUri x.uri uri && not (List.isEmpty x.errors) ->
            Some $"TypeErrors: %A{shown x.errors}"
        | TokenizerErrors x when sameUri x.uri uri && not (List.isEmpty x.errors) ->
            Some $"TokenizerErrors: %A{shown x.errors}"
        | PackageErrors x when not (List.isEmpty x.errors) ->
            Some $"PackageErrors ({x.uri}): %A{shown x.errors}"
        | TracedError x -> Some (renderTracedError x.message x.trace)
        | _ -> None

    let private diagnosticForOther = function
        | TypeErrors x when not (List.isEmpty x.errors) -> Some $"TypeErrors ({x.uri}): %A{shown x.errors}"
        | ParserErrors x when not (List.isEmpty x.errors) -> Some $"ParserErrors ({x.uri}): %A{shown x.errors}"
        | TokenizerErrors x when not (List.isEmpty x.errors) -> Some $"TokenizerErrors ({x.uri}): %A{shown x.errors}"
        | _ -> None

    let private diagnosticUri = function
        | TypeErrors x -> Some x.uri
        | ParserErrors x -> Some x.uri
        | TokenizerErrors x -> Some x.uri
        | _ -> None

    let private relatedClosure (inputPath : string) =
        let files = HashSet<string>(StringComparer.OrdinalIgnoreCase)
        let seen = HashSet<string>(StringComparer.OrdinalIgnoreCase)
        let rec owner (dir : DirectoryInfo) =
            if isNull dir then null
            elif File.Exists(spiproj_suffix dir.FullName) then dir.FullName
            else owner dir.Parent
        let rec walk (dir : string) =
            let project = spiproj_suffix dir
            if seen.Add(Path.GetFullPath dir) && File.Exists project then
                match schema (dir, File.ReadAllText project) with
                | Ok parsed ->
                    let rec add = function
                        | FileHierarchy.File(_, (_, path), _) -> files.Add(normalizeUri (SpiralFileSystem.new_file_uri path)) |> ignore
                        | FileHierarchy.Directory(_, _, _, children) -> List.iter add children
                    List.iter add parsed.modules
                    for package in parsed.packages do walk (snd package.dir)
                | Error _ -> ()
        match owner (DirectoryInfo(Path.GetDirectoryName(Path.GetFullPath inputPath))) with
        | null -> files
        | root -> walk root; files

    type private DiagnosticRouter() =
        let sync = obj ()
        let mutable active : (string * Threading.Tasks.TaskCompletionSource<string>) option = None
        let mutable related : string option = None
        let mutable entryTypeErrors : string option = None
        let mutable closure : HashSet<string> = null
        let mutable accepted = 0
        let mutable lastKind = "none"
        let mutable lastAt = DateTime.UtcNow
        let mutable pumping = false
        let mutable pendingFatal = false
        let mutable begun = DateTime.UtcNow

        member _.SetClosure(files : HashSet<string>) = lock sync (fun () -> closure <- files)

        member _.Begin(uri) =
            let waiter =
                new Threading.Tasks.TaskCompletionSource<string>(
                    Threading.Tasks.TaskCreationOptions.RunContinuationsAsynchronously)
            lock sync (fun () ->
                active <- Some (uri, waiter)
                related <- None
                entryTypeErrors <- None
                accepted <- 0
                lastKind <- "none"
                pendingFatal <- false
                begun <- DateTime.UtcNow)
            waiter

        member _.Clear(waiter : Threading.Tasks.TaskCompletionSource<string>) =
            lock sync (fun () ->
                match active with
                | Some (_, current) when Object.ReferenceEquals(current, waiter) -> active <- None
                | _ -> ())

        member _.Pumping = lock sync (fun () -> pumping || pendingFatal)

        member _.Explain() =
            lock sync (fun () ->
                let seconds (moment : DateTime) = (DateTime.UtcNow - moment).TotalSeconds.ToString "F1"
                let last = if accepted = 0 then "none" else lastKind + " " + seconds lastAt + " s ago"
                let held = match related with Some text -> "; held back: " + text.Split('\n').[0] | None -> ""
                $"router: {accepted} diagnostics since the request, last {last}; pump busy {pumping}; fatal in its grace delay {pendingFatal}; waited {seconds begun} s{held}")

        member this.Accept(message : ClientErrorsRes) =
            lock sync (fun () -> pumping <- true)
            try this.Route message
            finally
                let kind = (fst (FSharpValue.GetUnionFields(message, typeof<ClientErrorsRes>))).Name
                lock sync (fun () ->
                    pumping <- false
                    accepted <- accepted + 1
                    lastKind <- kind
                    lastAt <- DateTime.UtcNow)

        member private _.Route(message : ClientErrorsRes) =
            if traceDiagnostics then eprintfn "[diagnostic] %A" message
            match message with
            | FatalError fatal when lock sync (fun () -> entryTypeErrors.IsSome) ->
                lock sync (fun () ->
                    match active with
                    | Some (_, waiter) -> waiter.TrySetResult($"FatalError: {fatal}") |> ignore
                    | None -> ())
            | FatalError fatal ->
                let pending = lock sync (fun () -> active)
                match pending with
                | Some (_, waiter) ->
                    lock sync (fun () -> pendingFatal <- true)
                    Threading.Tasks.Task.Delay(fatalGraceMs).ContinueWith(fun (_ : Threading.Tasks.Task) ->
                        lock sync (fun () ->
                            pendingFatal <- false
                            match active with
                            | Some (_, current) when Object.ReferenceEquals(current, waiter) ->
                                current.TrySetResult($"FatalError: {fatal}") |> ignore
                            | _ -> ()))
                    |> ignore
                | None -> ()
            | _ ->
                lock sync (fun () ->
                    match active with
                    | Some (uri, waiter) ->
                        match diagnosticFor uri message with
                        | Some diagnostic when (match message with TypeErrors _ -> true | _ -> false) ->
                            entryTypeErrors <- Some diagnostic
                            Threading.Tasks.Task.Delay(fatalAfterTypeErrorsMs).ContinueWith(fun (_ : Threading.Tasks.Task) ->
                                let parseDetail = lock sync (fun () -> match related with Some text when text.StartsWith "ParserErrors" -> $"\n{text}" | _ -> "")
                                waiter.TrySetResult(diagnostic + parseDetail) |> ignore)
                            |> ignore
                        | Some diagnostic -> waiter.TrySetResult(diagnostic) |> ignore
                        | None ->
                            let outsideClosure = match diagnosticUri message with Some other -> not (sameUri other uri) && not (isNull closure) && not (closure.Contains(normalizeUri other)) | None -> false
                            match (if outsideClosure then None else diagnosticForOther message) with
                            | Some text ->
                                related <- Some text
                                match message with
                                | ParserErrors _ -> eprintfn "warning: %s (blocks that fail to parse are left out of their module)" text
                                | _ -> ()
                            | None -> ()
                    | None -> ())

    type private RevisionAction =
        | OpenSource of string
        | SourceUnchanged
        | ChangeSource of fromLine : int * nearToLine : int * lines : string []

    type private SourceRevisionStore() =
        let sources = Dictionary<string,string>(StringComparer.Ordinal)
        let splitLines (source : string) =
            source.Split([|"\r\n"; "\r"; "\n"|], StringSplitOptions.None)

        member _.Plan(uri, source) =
            match sources.TryGetValue uri with
            | false, _ -> OpenSource source
            | true, previous when String.Equals(previous, source, StringComparison.Ordinal) -> SourceUnchanged
            | true, previous ->
                let nearTo = splitLines previous |> Array.length
                let lines = splitLines source
                ChangeSource(0, nearTo, lines)

        member _.Commit(uri, source) =
            sources.[uri] <- source

        member _.Forget(uri : string) = sources.Remove uri |> ignore

        member _.TryText(uri : string) =
            match sources.TryGetValue uri with
            | true, text -> Some text
            | _ -> None

        member _.ForgetUnder(prefix : string) =
            sources.Keys |> Seq.filter (fun uri -> uri.StartsWith(prefix, StringComparison.OrdinalIgnoreCase)) |> Array.ofSeq |> Array.iter (fun uri -> sources.Remove uri |> ignore)

    let private sessionManifests = Dictionary<string, string>(StringComparer.OrdinalIgnoreCase)
    let private reopenChangedManifest (supervisor : Ch<SupervisorReq>) (revisions : SourceRevisionStore) (inputPath : string) =
        let rec find (directory : DirectoryInfo) =
            if isNull directory then None
            else
                let candidate = spiproj_suffix directory.FullName
                if File.Exists candidate then Some candidate else find directory.Parent
        match find (Directory.GetParent inputPath) with
        | None -> ()
        | Some manifest ->
            let text = File.ReadAllText manifest
            let changed =
                lock sessionManifests (fun () ->
                    match sessionManifests.TryGetValue manifest with
                    | true, previous when String.Equals(previous, text, StringComparison.Ordinal) -> false
                    | seen, _ ->
                        sessionManifests.[manifest] <- text
                        seen)
            if changed then
                let packageUri = Path.GetDirectoryName manifest |> SpiralFileSystem.normalize_path |> SpiralFileSystem.new_file_uri
                Hopac.run (supervisor *<+ fileDeleteRequest [| packageUri |])
                revisions.ForgetUnder packageUri
                let manifestUri = manifest |> SpiralFileSystem.normalize_path |> SpiralFileSystem.new_file_uri
                Hopac.run (supervisor *<+ projectFileChangeRequest manifestUri text)

    type private CachedCompilation =
        {
        fingerprint : string
        generated : string
        binding : string
        }

    type private CompilationCache(reuse : bool) =
        let entries = Dictionary<string,CachedCompilation>(StringComparer.Ordinal)
        let key uri backend = backend + "\u0000" + uri

        member _.Reuse = reuse

        member _.TryGet(uri, backend, fingerprint) =
            match entries.TryGetValue(key uri backend) with
            | true, cached when String.Equals(cached.fingerprint, fingerprint, StringComparison.Ordinal) -> Some cached
            | _ -> None

        member _.Put(uri, backend, fingerprint, generated, binding) =
            entries.[key uri backend] <-
                {
                fingerprint = fingerprint
                generated = generated
                binding = binding
                }

    let private filesUnder (root : string) (skipDirectory : string -> bool) : string seq =
        let visited = System.Collections.Generic.HashSet<string>(StringComparer.OrdinalIgnoreCase)
        let rec walk (directory : string) : string seq =
            seq {
                let info = DirectoryInfo directory
                let real = match info.ResolveLinkTarget true with null -> info.FullName | target -> target.FullName
                if visited.Add real then
                    yield! Directory.EnumerateFiles directory
                    for child in Directory.EnumerateDirectories directory do
                        if not (skipDirectory (Path.GetFileName child)) then yield! walk child
            }
        walk root

    let private sourceGraphFingerprint (inputPath : string) =
        let relevantSource (path : string) =
            let name = Path.GetFileName(path)
            let extension = Path.GetExtension(path)
            String.Equals(name, "package.spiproj", StringComparison.OrdinalIgnoreCase)
            || String.Equals(name, "spiral.toml", StringComparison.OrdinalIgnoreCase)
            || String.Equals(extension, ".spi", StringComparison.OrdinalIgnoreCase)
            || String.Equals(extension, ".spir", StringComparison.OrdinalIgnoreCase)
        let roots = ResizeArray<string>()
        let addRoot (value : string) =
            if not (String.IsNullOrWhiteSpace value) then
                let full = Path.GetFullPath value
                if Directory.Exists full && not (roots.Contains full) then roots.Add full
        addRoot (Path.GetDirectoryName inputPath)
        addRoot (Environment.GetEnvironmentVariable "SPIRAL_COMPILER_PACKAGE_DIR")
        let files =
            roots
            |> Seq.collect (fun root -> filesUnder root (fun _ -> false))
            |> Seq.filter relevantSource
            |> Seq.map Path.GetFullPath
            |> Seq.distinct
            |> Seq.sort
            |> Seq.toArray
        use hash = IncrementalHash.CreateHash(HashAlgorithmName.SHA256)
        let appendText (value : string) = hash.AppendData(Encoding.UTF8.GetBytes value)
        for path in files do
            appendText path
            hash.AppendData([|0uy|])
            hash.AppendData(File.ReadAllBytes path)
            hash.AppendData([|0uy|])
        Convert.ToHexString(hash.GetHashAndReset())

    let private startDiagnosticPump errors (router : DiagnosticRouter) =
        errors
        |> FSharp.Control.AsyncSeq.iterAsync (fun message -> async { router.Accept message })
        |> Async.Start

    let private warmModulePipeline code =
        let defaultEnv = startupParse [|"--port"; "0"|]
        let state = wdiff_module_init_all defaultEnv true code
        state.parser.blocks
        |> List.iter (fun (_, parsed) -> Hopac.run parsed.block |> ignore)
        let rec drain stream =
            match Hopac.run stream with
            | Nil -> ()
            | Cons(_, next) -> drain next
        drain state.bundler

    let private directProjectCompileFsharp input output =
        try
            let inputPath = input |> Path.GetFullPath |> SpiralFileSystem.standardize_path
            let outputPath = output |> Path.GetFullPath
            let defaultEnv = startupParse [|"--port"; "0"|]
            let emptyState : SupervisorState =
                { packages = Map.empty
                  modules = Map.empty
                  packages_infer = {ok = Map.empty; error = Map.empty}
                  packages_prepass = {ok = Map.empty; error = Map.empty}
                  graph = mirrored_graph_empty
                  package_ids = Map.empty, Map.empty }
            let rec findOwner (directory : DirectoryInfo) =
                if isNull directory then failwith $"Cannot find spiral.toml or package.spiproj for {inputPath}"
                let candidate = directory.FullName |> SpiralFileSystem.standardize_path
                if File.Exists(spiproj_suffix candidate) then candidate else findOwner directory.Parent
            let packageDir = findOwner (Directory.GetParent inputPath)
            let _, state = proj_open defaultEnv emptyState (packageDir, None)
            let pid = (fst state.package_ids).[packageDir]
            let tc =
                match Map.tryFind pid state.packages_infer.ok with
                | Some value -> value
                | None -> failwith $"Direct project typecheck did not produce package {packageDir}"
            let rec findModuleId = function
                | ProjFilesTree.File(mid, path, _) when String.Equals(path, inputPath, StringComparison.Ordinal) -> Some mid
                | ProjFilesTree.File _ -> None
                | ProjFilesTree.Directory(_, _, children) -> List.tryPick findModuleId children
            let mid = tc.files.files.tree |> List.tryPick findModuleId |> Option.defaultWith (fun () -> failwith $"Direct project input is not declared in package: {inputPath}")
            let typeState, typePropagated = tc.files.uids_file.[mid]
            let order, dirtyPackages = topological_sort' (fst state.graph) [packageDir]
            let prepassPackages =
                wdiff_projenvr_prepass defaultEnv (fst state.package_ids) state.packages state.packages_infer.ok state.packages_prepass (dirtyPackages, order.ToArray())
            let prepassPackage =
                match Map.tryFind pid prepassPackages.ok with
                | Some value -> value
                | None -> failwith $"Direct project prepass did not produce package {packageDir}"
            let prepassState, _ = prepassPackage.files.uids_file.[mid]
            let hasStateError, _ = Hopac.run typeState.state
            let hasPropagatedError, _ = Hopac.run typePropagated
            if hasStateError || hasPropagatedError then Error $"Direct project typecheck rejected {inputPath}"
            else
                let env = Hopac.run (prepass_results_summary prepassState.result)
                let compileTerm termName =
                    let term =
                        Map.tryFind (spiral_compiler.TermNameIdOps.create termName) env.term
                        |> Option.defaultWith (fun () -> failwith $"Cannot find `{termName}` in file {Path.GetFileNameWithoutExtension inputPath}.")
                    let prototypes_instances = Dictionary(env.prototypes_instances)
                    let nominals =
                        let table = HashConsTable()
                        let values = Dictionary()
                        env.nominals |> Map.iter (fun key value -> values.Add(key, nominal_add table key value))
                        values
                    let (arguments, _), body = PartEvalSeams.with_conflict_restart (fun inline_restart -> peval {prototypes_instances = prototypes_instances; nominals = nominals; backend = "Fsharp"; inline_restart = inline_restart} term)
                    termName, body, arguments
                let directTerms =
                    match Environment.GetEnvironmentVariable "SPIRAL_DIRECT_TERMS" with
                    | null | "" -> [||]
                    | value ->
                        value.Split([|','|], StringSplitOptions.RemoveEmptyEntries)
                        |> Array.map (fun term -> term.Trim())
                        |> Array.filter (String.IsNullOrWhiteSpace >> not)
                if directTerms.Length = 0 then
                    let _, body, arguments = compileTerm "main"
                    let generated = codegenFsharp body arguments
                    let binding = discoverEntryBinding generated
                    let parent = Path.GetDirectoryName outputPath
                    if not (String.IsNullOrWhiteSpace parent) then Directory.CreateDirectory parent |> ignore
                    File.WriteAllText(outputPath, generated)
                    writeEntryManifest outputPath binding generated.Length "direct-project" "Fsharp"
                    Ok (generated.Length, binding, "direct-project")
                else
                    Directory.CreateDirectory outputPath |> ignore
                    let specialized = directTerms |> Array.map compileTerm
                    let compiled =
                        specialized
                        |> Array.map (fun (termName, body, arguments) ->
                            let generated = codegenFsharp body arguments
                            let binding = discoverEntryBinding generated
                            termName, generated, binding)
                    let mutable generatedBytes = 0
                    for termName, generated, binding in compiled do
                        let termOutput = Path.Combine(outputPath, termName + ".fsx")
                        File.WriteAllText(termOutput, generated)
                        writeEntryManifest termOutput binding generated.Length "direct-project-multi" "Fsharp"
                        generatedBytes <- generatedBytes + generated.Length
                    let binding = if compiled.Length = 1 then let _, _, value = compiled.[0] in value else "multi"
                    Ok (generatedBytes, binding, "direct-project-multi")
        with error -> Error error.Message


    let private multiFileSuffixes (backend : string) =
        match spiral_compiler.Backend.parse backend with
        | Some spiral_compiler.CppCudaBackend -> Some [ ".corelib.hpp"; ".hpp"; ".cpp"; ".cu" ]
        | Some spiral_compiler.PythonCudaBackend -> Some [ "_auto.py"; ".py" ]
        | Some spiral_compiler.GleamBackend
        | Some spiral_compiler.LuaBackend
        | Some spiral_compiler.FsharpBackend
        | Some spiral_compiler.RustBackend
        | Some spiral_compiler.PascalBackend
        | Some spiral_compiler.ZigBackend
        | Some spiral_compiler.WasmBackend
        | Some spiral_compiler.WgslBackend
        | Some spiral_compiler.CalyxBackend
        | Some spiral_compiler.KotlinBackend
        | Some spiral_compiler.SwiftBackend
        | Some spiral_compiler.OpenQasmBackend
        | Some spiral_compiler.EbpfBackend
        | Some spiral_compiler.LeanBackend
        | Some spiral_compiler.BendBackend
        | Some spiral_compiler.TypeScriptBackend
        | Some spiral_compiler.CBackend
        | None -> None

    let private primaryExtension (backend : string) =
        match spiral_compiler.Backend.parse backend with
        | Some spiral_compiler.CBackend -> Some ".c"
        | Some spiral_compiler.RustBackend -> Some ".rs"
        | Some spiral_compiler.PascalBackend -> Some ".pas"
        | Some spiral_compiler.ZigBackend -> Some ".zig"
        | Some spiral_compiler.FsharpBackend -> Some ".fsx"
        | Some spiral_compiler.LuaBackend -> Some ".lua"
        | Some spiral_compiler.GleamBackend -> Some ".gleam"
        | Some spiral_compiler.WasmBackend -> Some ".wat"
        | Some spiral_compiler.WgslBackend -> Some ".wgsl"
        | Some spiral_compiler.CalyxBackend -> Some ".futil"
        | Some spiral_compiler.KotlinBackend -> Some ".kt"
        | Some spiral_compiler.SwiftBackend -> Some ".swift"
        | Some spiral_compiler.OpenQasmBackend -> Some ".qasm"
        | Some spiral_compiler.EbpfBackend -> Some ".ebpf"
        | Some spiral_compiler.LeanBackend -> Some ".lean"
        | Some spiral_compiler.BendBackend -> Some ".bend"
        | Some spiral_compiler.TypeScriptBackend -> Some ".ts"
        | _ -> None

    let private optionalSiblingSuffixes (backend : string) =
        match spiral_compiler.Backend.parse backend with
        | Some spiral_compiler.GleamBackend -> [ "_ffi.erl"; "_ffi.mjs" ]
        | Some spiral_compiler.LuaBackend
        | Some spiral_compiler.FsharpBackend
        | Some spiral_compiler.RustBackend
        | Some spiral_compiler.PascalBackend
        | Some spiral_compiler.ZigBackend
        | Some spiral_compiler.WasmBackend
        | Some spiral_compiler.WgslBackend
        | Some spiral_compiler.CalyxBackend
        | Some spiral_compiler.KotlinBackend
        | Some spiral_compiler.SwiftBackend
        | Some spiral_compiler.OpenQasmBackend
        | Some spiral_compiler.EbpfBackend
        | Some spiral_compiler.LeanBackend
        | Some spiral_compiler.BendBackend
        | Some spiral_compiler.TypeScriptBackend
        | Some spiral_compiler.CBackend
        | Some spiral_compiler.PythonCudaBackend
        | Some spiral_compiler.CppCudaBackend
        | None -> []

    let private promotedTestEntry : (string * string) option ref = ref None

    let private selectTestEntry (supervisor : Ch<SupervisorReq>) (revisions : SourceRevisionStore) (uri : string) (testEntry : string option) =
        let wanted = testEntry |> Option.map (fun name -> uri, name)
        if promotedTestEntry.Value <> wanted then
            match promotedTestEntry.Value with
            | Some (previous, _) when previous <> uri ->
                select_test_entry previous None
                match revisions.TryText previous with
                | Some text -> Hopac.run (supervisor *<+ fileOpenRequest previous text)
                | None -> ()
            | _ -> ()
            revisions.Forget uri
            promotedTestEntry.Value <- wanted
        select_test_entry uri testEntry

    let private compileOneTestUnlocked
        (supervisor : Ch<SupervisorReq>)
        (router : DiagnosticRouter)
        (revisions : SourceRevisionStore)
        (cache : CompilationCache)
        (jobVal : (IVar<string option> -> Job<unit>) -> Threading.Tasks.Task<string>)
        backend input output (testEntry : string option) =
        try
            let inputPath = input |> Path.GetFullPath |> SpiralFileSystem.normalize_path
            let outputPath = output |> Path.GetFullPath
            let code = File.ReadAllText inputPath
            let uri = inputPath |> SpiralFileSystem.new_file_uri
            reopenChangedManifest supervisor revisions inputPath
            selectTestEntry supervisor revisions uri testEntry
            let revision = revisions.Plan(uri, code)
            let fingerprint = if cache.Reuse then sourceGraphFingerprint inputPath else ""
            let multiFile = multiFileSuffixes backend
            let started = DateTime.UtcNow
            let cached =
                match revision with
                | SourceUnchanged when multiFile.IsNone && List.isEmpty (optionalSiblingSuffixes backend) && cache.Reuse && testEntry.IsNone -> cache.TryGet(uri, backend, fingerprint)
                | _ -> None
            let revisionMode =
                match cached, revision with
                | Some _, _ -> "cache-hit"
                | None, OpenSource _ -> "open"
                | None, SourceUnchanged -> "unchanged"
                | None, ChangeSource _ -> "change"
            if cached.IsNone then warmModulePipeline code
            let awaitCoreWrite (path : string) (text : string) =
                let deadline = DateTime.UtcNow.AddSeconds 5.0
                let mutable landed = false
                while not landed && DateTime.UtcNow < deadline do
                    landed <- (try File.Exists path && File.ReadAllText path = text with _ -> false)
                    if not landed then Threading.Thread.Sleep 20
                landed
            let rec writeWithRetry (path : string) (text : string) attempt =
                try File.WriteAllText(path, text)
                with :? IOException when attempt < 250 ->
                    Threading.Thread.Sleep 20
                    writeWithRetry path text (attempt + 1)
            let coreOutputs =
                let coreBase = Path.ChangeExtension(inputPath, null)
                match multiFile with
                | Some suffixes -> suffixes |> List.map (fun suffix -> coreBase + suffix)
                | None -> Path.ChangeExtension(inputPath, Path.GetExtension outputPath) :: (optionalSiblingSuffixes backend |> List.map (fun suffix -> coreBase + suffix))
            let outputStem = Path.Combine(Path.GetDirectoryName(Path.GetFullPath outputPath), Path.GetFileNameWithoutExtension outputPath)
            let elsewhere = not (String.Equals(Path.GetFullPath(Path.ChangeExtension(inputPath, null)), outputStem, StringComparison.OrdinalIgnoreCase))
            let direct = elsewhere && (multiFile.IsSome || primaryExtension backend = Some (Path.GetExtension outputPath))
            let coreStem = if direct then outputStem else Path.ChangeExtension(inputPath, null)
            let coreSnapshots =
                if elsewhere && not direct then coreOutputs |> List.map (fun path -> path, (if File.Exists path then Some (File.ReadAllBytes path) else None))
                else []
            let restoreCoreOutputs () =
                for path, before in coreSnapshots do
                    try
                        match before with
                        | Some bytes -> if not (File.Exists path && File.ReadAllBytes path = bytes) then File.WriteAllBytes(path, bytes)
                        | None -> if File.Exists path then File.Delete path
                    with _ -> ()
            router.SetClosure(relatedClosure inputPath)
            let waiter = router.Begin uri
            try
                if cached.IsNone then
                    match revision with
                    | OpenSource source ->
                        openOwningProject supervisor inputPath
                        fileOpenRequest uri source
                        |> fun request -> Hopac.run (supervisor *<+ request)
                        revisions.Commit(uri, code)
                    | ChangeSource(fromLine, nearToLine, lines) ->
                        fileChangeRequest uri fromLine nearToLine lines
                        |> fun request -> Hopac.run (supervisor *<+ request)
                        revisions.Commit(uri, code)
                    | SourceUnchanged -> ()

                let buildTask =
                    match cached with
                    | Some cached -> Threading.Tasks.Task.FromResult cached.generated
                    | None ->
                        jobVal (fun result ->
                            buildFileRequest uri backend (if direct then outputStem else "") result
                            |> fun request -> supervisor *<+ request)
                let winner =
                    Threading.Tasks.Task.WhenAny(buildTask :> Threading.Tasks.Task, waiter.Task :> Threading.Tasks.Task)
                        .GetAwaiter().GetResult()

                if Object.ReferenceEquals(winner, waiter.Task) then
                    Error (waiter.Task.GetAwaiter().GetResult())
                else
                    let generated = buildTask.GetAwaiter().GetResult()
                    if isNull generated then
                        let rec awaitBusyPump (until : DateTime) =
                            if waiter.Task.Wait(TimeSpan.FromMilliseconds 500.0) then true
                            elif router.Pumping && DateTime.UtcNow < until then awaitBusyPump until
                            else false
                        if waiter.Task.Wait(TimeSpan.FromMilliseconds(float (fatalGraceMs + 10000))) || awaitBusyPump (DateTime.UtcNow.AddSeconds 120.0) then Error (waiter.Task.GetAwaiter().GetResult())
                        else Error $"BuildFile returned no code and no diagnostic arrived ({router.Explain()})"
                    else
                        let coreWrites = cached.IsNone
                        let asWritten = generated
                        let parent = Path.GetDirectoryName outputPath
                        if not (String.IsNullOrWhiteSpace parent) then Directory.CreateDirectory parent |> ignore
                        let coreFile = coreStem + Path.GetExtension outputPath
                        let manifestOf (stem : string) = stem + ".spiral-parts"
                        let splitParts =
                            let manifest = manifestOf coreStem
                            if multiFile.IsNone && coreWrites && File.Exists manifest && File.GetLastWriteTimeUtc manifest >= started.AddSeconds -2.0 then
                                Some ((".rs" :: (File.ReadAllLines manifest |> Array.filter (String.IsNullOrWhiteSpace >> not) |> List.ofArray)) @ [ ".spiral-parts" ])
                            else None
                        if multiFile.IsNone && splitParts.IsNone && coreWrites && spiral_compiler.Backend.parse backend = Some spiral_compiler.RustBackend then
                            let outStem = Path.Combine(Path.GetDirectoryName outputPath, Path.GetFileNameWithoutExtension outputPath)
                            for stem in List.distinct [ Path.ChangeExtension(inputPath, null); outStem ] do
                                let manifest = manifestOf stem
                                if File.Exists manifest && File.GetLastWriteTimeUtc manifest < started.AddSeconds -2.0 then
                                    for suffix in File.ReadAllLines manifest |> Array.filter (String.IsNullOrWhiteSpace >> not) do
                                        try File.Delete(stem + suffix) with _ -> ()
                                    try File.Delete manifest with _ -> ()
                        match (match multiFile with Some suffixes -> Some suffixes | None -> splitParts) with
                        | Some suffixes ->
                            let coreBase = coreStem
                            let outBase = Path.Combine(Path.GetDirectoryName outputPath, Path.GetFileNameWithoutExtension outputPath)
                            let deadline = DateTime.UtcNow.AddSeconds 5.0
                            let landed (suffix : string) =
                                let path = coreBase + suffix
                                File.Exists path && File.GetLastWriteTimeUtc path >= started.AddSeconds -2.0
                            while not (suffixes |> List.forall landed) && DateTime.UtcNow < deadline do
                                Threading.Thread.Sleep 20
                            if not (String.Equals(Path.GetFullPath coreBase, Path.GetFullPath outBase, StringComparison.OrdinalIgnoreCase)) then
                                let coreInclude = $"#include \"{Path.GetFileName coreBase}."
                                let outInclude = $"#include \"{Path.GetFileName outBase}."
                                for suffix in suffixes do
                                    let source = coreBase + suffix
                                    if File.Exists source then
                                        if suffix = ".hpp" || suffix = ".cpp" || suffix = ".cu" then
                                            File.WriteAllText(outBase + suffix, File.ReadAllText(source).Replace(coreInclude, outInclude))
                                        elif suffix = ".py" then
                                            File.WriteAllText(outBase + suffix, File.ReadAllText(source).Replace($"from {Path.GetFileName coreBase}_auto import *", $"from {Path.GetFileName outBase}_auto import *"))
                                        else File.Copy(source, outBase + suffix, true)
                        | None ->
                            let generated =
                                if coreWrites && not (List.isEmpty (optionalSiblingSuffixes backend)) then
                                    let deadline = DateTime.UtcNow.AddSeconds 5.0
                                    while not (File.Exists coreFile && File.GetLastWriteTimeUtc coreFile >= started.AddSeconds -2.0) && DateTime.UtcNow < deadline do
                                        Threading.Thread.Sleep 20
                                    File.ReadAllText coreFile
                                else generated
                            if coreWrites && String.Equals(Path.GetFullPath coreFile, outputPath, StringComparison.OrdinalIgnoreCase) then
                                if direct && not (String.Equals(generated, asWritten, StringComparison.Ordinal)) then writeWithRetry outputPath generated 0
                                elif not (awaitCoreWrite outputPath generated) then writeWithRetry outputPath generated 0
                            else
                                writeWithRetry outputPath generated 0
                                if coreWrites && not coreSnapshots.IsEmpty then awaitCoreWrite coreFile generated |> ignore
                            let siblingBase = Path.Combine(Path.GetDirectoryName outputPath, Path.GetFileName(Path.ChangeExtension(inputPath, null)))
                            let coreBase = if direct then siblingBase else Path.ChangeExtension(inputPath, null)
                            if coreWrites && not (String.Equals(Path.GetFullPath coreBase, Path.GetFullPath siblingBase, StringComparison.OrdinalIgnoreCase)) then
                                for suffix in optionalSiblingSuffixes backend do
                                    let source = coreBase + suffix
                                    if File.Exists source && File.GetLastWriteTimeUtc source >= started.AddSeconds -2.0 then File.Copy(source, siblingBase + suffix, true)
                                    elif File.Exists(siblingBase + suffix) then File.Delete(siblingBase + suffix)
                        restoreCoreOutputs ()
                        let binding =
                            match cached with
                            | Some cached -> cached.binding
                            | None when String.Equals(backend, "Fsharp", StringComparison.Ordinal) -> discoverEntryBinding generated
                            | None -> "main"
                        if multiFile.IsNone && splitParts.IsNone && List.isEmpty (optionalSiblingSuffixes backend) && cache.Reuse && testEntry.IsNone then cache.Put(uri, backend, fingerprint, generated, binding)
                        writeEntryManifest outputPath binding generated.Length revisionMode backend
                        Ok (generated.Length, binding, revisionMode)
            finally
                restoreCoreOutputs ()
                router.Clear waiter
        with error -> Error error.Message

    let private compileOneTest supervisor router revisions cache jobVal backend (input : string) output (testEntry : string option) =
        compileOneTestUnlocked supervisor router revisions cache jobVal backend input output testEntry

    let private compileTestEntry supervisor router (revisions : SourceRevisionStore) cache jobVal backend (input : string) output (testEntry : string option) =
        match compileOneTest supervisor router revisions cache jobVal backend input output testEntry with
        | Error _ when testEntry.IsSome && shared_test_entries_active () ->
            let uri = input |> Path.GetFullPath |> SpiralFileSystem.normalize_path |> SpiralFileSystem.new_file_uri
            shared_test_entries_suspended <- true
            try
                revisions.Forget uri
                compileOneTest supervisor router revisions cache jobVal backend input output testEntry
            finally
                shared_test_entries_suspended <- false
                revisions.Forget uri
        | result -> result

    let private compileOne supervisor router revisions cache jobVal backend input output =
        compileOneTest supervisor router revisions cache jobVal backend input output None

    let private decodeRustStringLiteral (literal : string) =
        let value = System.Text.Json.JsonSerializer.Deserialize<string>(literal)
        if isNull value then failwith "canonical plan IR contains a null Rust string literal"
        value

    let private planFieldHex (value : string) =
        Convert.ToHexString(Encoding.UTF8.GetBytes value).ToLowerInvariant()

    let private lowerPlanIrManifest (code : string) =
        let argument = "(?:\\\"(?:\\\\.|[^\\\"\\\\])*\\\"|v[0-9]+(?:\\.clone\\(\\))?)"
        let marker = Regex(
            "(?m)^[ \\t]*RustPlanOp\\((?<op>" + argument + "),[ \\t]*(?<target>" + argument + "),[ \\t]*(?<expected>" + argument + "),[ \\t]*(?<payload>" + argument + "),[ \\t]*(?<effect>" + argument + ")\\);[ \\t]*\\r?$",
            RegexOptions.CultureInvariant)
        let binding = Regex(
            "(?m)^[ \\t]*let (?<name>v[0-9]+): Rc<str> = Rc::<str>::from\\((?<value>\\\"(?:\\\\.|[^\\\"\\\\])*\\\")\\);[ \\t]*\\r?$",
            RegexOptions.CultureInvariant)
        let spiralMain = Regex.Match(code, "(?m)^fn spiral_main\\(\\) -> i32 \\{")
        if not spiralMain.Success then failwith "canonical plan IR lowering could not locate spiral_main"
        let bodyMatch = Regex.Match(code.Substring(spiralMain.Index), @"(?ms)^fn spiral_main\(\) -> i32 \{\r?\n(?<body>.*?)^\}")
        if not bodyMatch.Success then failwith "canonical plan IR has no complete entry body"
        let spiralBody = bodyMatch.Groups.["body"].Value
        let markers = marker.Matches spiralBody
        if markers.Count = 0 then failwith "canonical plan IR provider emitted no RustPlanOp markers"
        if marker.Matches(code).Count <> markers.Count then
            failwith "canonical plan IR markers must be contained entirely in spiral_main"
        let remainder = binding.Replace(marker.Replace(spiralBody, ""), "").Trim()
        if not (Regex.IsMatch(remainder, @"\A(?:return\s+)?0(?:i32|i64|u32|u64|i8|i16|u8|u16|isize|usize)?;?\s*\z")) then
            failwith "canonical plan IR requires unconditional markers and a zero return; runtime control flow or unresolved operations are not attestable"
        let bindings =
            binding.Matches spiralBody
            |> Seq.cast<Match>
            |> Seq.map (fun item -> item.Groups.["name"].Value, item.Groups.["value"].Value |> decodeRustStringLiteral)
            |> Map.ofSeq
        let resolve (raw : string) =
            if raw.StartsWith("\"") then decodeRustStringLiteral raw
            else
                let name = raw.Split('.')[0]
                match Map.tryFind name bindings with
                | Some value -> value
                | None -> failwith $"canonical plan IR references an unresolved generated string binding: {raw}"
        let rows =
            markers
            |> Seq.cast<Match>
            |> Seq.map (fun item ->
                [| "op"
                   item.Groups.["op"].Value |> resolve |> planFieldHex
                   item.Groups.["target"].Value |> resolve |> planFieldHex
                   item.Groups.["expected"].Value |> resolve |> planFieldHex
                   item.Groups.["payload"].Value |> resolve |> planFieldHex
                   item.Groups.["effect"].Value |> resolve |> planFieldHex |]
                |> String.concat "\t")
            |> Seq.toArray
        String.concat Environment.NewLine (Array.append [| "RIG-PLAN-IR\t1" |] rows) + Environment.NewLine

    let private temporaryAttestationPath extension =
        Path.Combine(Path.GetTempPath(), $"spiral-attestation-{Guid.NewGuid():N}{extension}")

    let private deleteAttestationArtifacts outputPath =
        for path in [ outputPath; outputPath + ".spiral-entry" ] do
            try if File.Exists path then File.Delete path with _ -> ()

    let mutable private checkSessionState : SupervisorState option = None

    let private runDedup (args : string list) =
        match args with
        | [ input ] when File.Exists input || Directory.Exists input ->
            try
                let inputPath = input |> Path.GetFullPath |> SpiralFileSystem.standardize_path
                let rec findOwner (directory : DirectoryInfo) =
                    if isNull directory then failwith $"Cannot find spiral.toml or package.spiproj for {inputPath}"
                    let candidate = directory.FullName |> SpiralFileSystem.standardize_path
                    if File.Exists(spiproj_suffix candidate) then candidate else findOwner directory.Parent
                let packageDir = findOwner (if Directory.Exists inputPath then DirectoryInfo inputPath else Directory.GetParent inputPath)
                let defaultEnv = startupParse [|"--port"; "0"|]
                let emptyState : SupervisorState =
                    { packages = Map.empty; modules = Map.empty
                      packages_infer = {ok = Map.empty; error = Map.empty}
                      packages_prepass = {ok = Map.empty; error = Map.empty}
                      graph = mirrored_graph_empty; package_ids = Map.empty, Map.empty }
                let _, state = proj_open defaultEnv emptyState (packageDir, None)
                if not state.packages_infer.error.IsEmpty then failwith $"Package graph rejected: {packageDir}"
                let order, dirtyPackages = topological_sort' (fst state.graph) [packageDir]
                let prepassPackages =
                    wdiff_projenvr_prepass defaultEnv (fst state.package_ids) state.packages state.packages_infer.ok state.packages_prepass (dirtyPackages, order.ToArray())
                let definitions = ResizeArray<PrepassDedup.Definition> ()
                for KeyValue(pid, prepassPackage) in prepassPackages.ok do
                    match Map.tryFind pid state.packages_infer.ok with
                    | None -> ()
                    | Some tc ->
                        let rec files node acc =
                            match node with
                            | ProjFilesTree.File(mid, path, _) -> (mid, path) :: acc
                            | ProjFilesTree.Directory(_, _, children) -> List.foldBack files children acc
                        for mid, path in List.foldBack files tc.files.files.tree [] do
                            let slot = if mid < prepassPackage.files.uids_file.Length then prepassPackage.files.uids_file.[mid] else Unchecked.defaultof<_>
                            if not (isNull (box slot)) && not (isNull (box (fst slot))) then
                                let moduleName = Path.GetFileNameWithoutExtension path
                                let rec items (stream : Stream<PrepassStateValue>) =
                                    match Hopac.run stream with
                                    | Cons((infer, addition, _), next) ->
                                        let env = match addition with AInclude x -> Some x | AIncludePrivate (_, x) -> Some x | AOpen _ -> None
                                        let add ((struct (from, _)) : VSCRange) (name : string) =
                                            match env |> Option.bind (fun env -> Map.tryFind (TermNameIdOps.create name) env.term) with
                                            | Some body -> definitions.Add { name = name; path = path; line = from.line + 1; module_name = moduleName; body = body }
                                            | None -> ()
                                        match Hopac.run infer.filled_top with
                                        | FInl(_, (range, name), _) -> add range name
                                        | FRecInl l -> for _, (range, name), _ in l do add range name
                                        | _ -> ()
                                        items next
                                    | Nil -> ()
                                items (fst slot).result
                let inScope (d : PrepassDedup.Definition) = d.path.StartsWith (packageDir + "/", StringComparison.Ordinal) || d.path.StartsWith (packageDir + "\\", StringComparison.Ordinal)
                let rows = if Environment.GetEnvironmentVariable "SPIRAL_DEDUP_SUBTREES" = "1" then PrepassDedup.subtrees inScope (List.ofSeq definitions) else PrepassDedup.report inScope (List.ofSeq definitions)
                for row in rows do printfn "%s" row
                eprintfn "dedup %s: %d definitions, %d in scope, %d rows" packageDir definitions.Count (definitions |> Seq.filter inScope |> Seq.length) rows.Length
                0
            with error ->
                eprintfn "dedup error: %s" error.Message
                2
        | _ -> eprintfn "usage: SpiralCompiler dedup <package dir | file in it>   (one row per duplicated definition: hash, DUPLICATE|LIB-COPY|LOCAL-WRAPPER|NAME-COLLISION, lib target, path:line, name, nodes)"; 2

    type private CheckScope =
        | ModulesOnly
        | WithCells

    module private ExpectedFails =
        type Cell = { file : string; name : string; first : int; last : int; code : string; text : string }
        let private failsLine = Text.RegularExpressions.Regex("^///-.*--fails\\s+(\\S+)\\s+\"([^\"]*)\"")
        let private errorLine = Text.RegularExpressions.Regex("^(.*?):(\\d+):(\\d+): ", Text.RegularExpressions.RegexOptions.Singleline)
        let cellsOf (path : string) : Cell list =
            let lines = try File.ReadAllLines path with _ -> [||]
            let cells = ResizeArray<Cell>()
            for i in 0 .. lines.Length - 1 do
                if lines.[i].StartsWith ":# " then
                    let mutable j = i - 1
                    let mutable found = None
                    while j >= 0 && lines.[j].StartsWith "///" do
                        let m = failsLine.Match lines.[j]
                        if m.Success then found <- Some (m.Groups.[1].Value, m.Groups.[2].Value)
                        j <- j - 1
                    match found with
                    | Some (code, text) ->
                        let mutable k = i + 1
                        while k < lines.Length && (lines.[k].Length = 0 || Char.IsWhiteSpace lines.[k].[0]) do k <- k + 1
                        cells.Add { file = path; name = lines.[i].Substring(3).Trim().TrimEnd('=').Trim(); first = i + 1; last = k; code = code; text = text }
                    | None -> ()
            List.ofSeq cells
        let owner (cells : Cell list) (error : string) : Cell option =
            let m = errorLine.Match error
            if not m.Success then None
            else
                let path, line = m.Groups.[1].Value, int m.Groups.[2].Value
                cells |> List.tryFind (fun c -> c.file = path && line >= c.first && line <= c.last && error.Contains c.code && error.Contains c.text)
        /// Errors inside a cell that declares `///- --fails CODE "text"` and carry that code and text are that cell's expected failure.
        /// Returns the unexpected errors, the cells that failed as declared, and the declared cells that did not fail.
        let split (cells : Cell list) (errors : string list) =
            let expected, unexpected = errors |> List.partition (fun e -> (owner cells e).IsSome)
            let hit = expected |> List.choose (owner cells) |> List.distinctBy (fun c -> c.file, c.name)
            let missed = cells |> List.filter (fun c -> not (hit |> List.exists (fun h -> h.file = c.file && h.name = c.name)))
            unexpected, hit, missed

    let private runCheckWith (full : bool) (scope : CheckScope) inputPath =
        check_lean <- not full
        check_stream <- not full && Environment.GetEnvironmentVariable "SPIRAL_CHECK_STREAM" <> "0"
        incremental_cutoff <- full && Environment.GetEnvironmentVariable "SPIRAL_CHECK_CUTOFF" <> "0"
        if scope = WithCells then Environment.SetEnvironmentVariable("SPIRAL_SHARED_TEST_ENTRIES", "1")
        try
            let inputPath = inputPath |> Path.GetFullPath |> SpiralFileSystem.standardize_path
            if not (File.Exists inputPath) then failwith $"Missing check input: {inputPath}"
            let rec findOwner (directory : DirectoryInfo) =
                if isNull directory then failwith $"Cannot find spiral.toml or package.spiproj for {inputPath}"
                let candidate = directory.FullName |> SpiralFileSystem.standardize_path
                if File.Exists(spiproj_suffix candidate) then candidate else findOwner directory.Parent
            let packageDir = findOwner (Directory.GetParent inputPath)
            if scope = WithCells then select_every_test_entry_under packageDir
            let emptyState : SupervisorState =
                { packages = Map.empty; modules = Map.empty
                  packages_infer = {ok = Map.empty; error = Map.empty}
                  packages_prepass = {ok = Map.empty; error = Map.empty}
                  graph = mirrored_graph_empty; package_ids = Map.empty, Map.empty }
            let state =
                match checkSessionState with
                | Some kept when Environment.GetEnvironmentVariable "CHECK_REPEAT_REOPEN" <> "1" -> kept
                | _ -> snd (proj_open (startupParse [|"--port"; "0"|]) (defaultArg checkSessionState emptyState) (packageDir, None))
            checkSessionState <- Some state
            let packageReasons =
                state.packages |> Map.toList |> List.collect (fun (dir, v) -> List.concat [v.errors_parse; v.errors_modules; v.errors_packages] |> List.map (fun (_, message) -> $"{dir}: {message}"))
            let reasonText = match packageReasons with [] -> "" | xs -> " Reasons: " + String.concat " | " xs
            if not state.packages_infer.error.IsEmpty then
                let failedPackages =
                    state.packages_infer.error
                    |> Map.toList
                    |> List.map (fun (pid, _) -> snd state.package_ids |> Map.tryFind pid |> Option.map string |> Option.defaultWith (fun () -> string pid))
                    |> String.concat ", "
                failwith $"Package graph rejected: {packageDir}; packages that failed to type check: {failedPackages}. {reasonText} A packages: entry that does not resolve (|core- needs SPIRAL_COMPILER_PACKAGE_DIR or a deps/The-Spiral-Language clone) leaves the packages importing it unchecked."
            let pid = (fst state.package_ids).[packageDir]
            let package = state.packages_infer.ok.[pid]
            let rec containsInput = function
                | ProjFilesTree.File(_, path, _) -> String.Equals(path, inputPath, StringComparison.Ordinal)
                | ProjFilesTree.Directory(_, _, children) -> List.exists containsInput children
            if not (package.files.files.tree |> List.exists containsInput) then
                failwith $"Check input is not declared in package: {inputPath}"
            let hasError, _ = Hopac.run package.result
            let rec files (tc : ProjStateTC) node acc =
                match node with
                | ProjFilesTree.File(mid,path,_) ->
                    let slot = if mid < tc.files.uids_file.Length then tc.files.uids_file.[mid] else Unchecked.defaultof<_>
                    if isNull (box slot) || isNull (box (fst slot)) then acc
                    else (path, fst slot) :: acc
                | ProjFilesTree.Directory(_,_,l) -> List.foldBack (files tc) l acc
            let rec availableErrors acc (stream : Stream<_>) =
                if Promise.Now.isFulfilled stream then
                    match Promise.Now.get stream with
                    | Cons((_, x : InferResult, _), next) -> availableErrors (acc @ x.errors) next
                    | Nil -> acc
                else acc
            let rec availableParseErrors acc (stream : BlockBundleState) =
                if Promise.Now.isFulfilled stream then
                    match Promise.Now.get stream with
                    | Cons((_, x : BlockBundleValue), next) -> availableParseErrors (acc @ x.errors) next
                    | Nil -> acc
                else acc
            let located (path : string) (error : RString) =
                let (struct (a, _)), message = error
                $"{path}:{a.line + 1}:{a.character + 1}: {message}"
            let parseErrors =
                (try
                    List.foldBack (files package) package.files.files.tree []
                    |> List.collect (fun (path, file) -> let _, _, bundles = file.input in availableParseErrors [] bundles |> List.map (located path))
                 with ex -> [$"(could not list the parser's errors: {ex.GetType().Name}: {ex.Message})"])
            let deferredCellFiles =
                if scope = WithCells then
                    cells_unsafe_files |> Seq.map (fun kv -> kv.Key) |> Seq.filter (fun k -> k.StartsWith (packageDir.TrimEnd '/' + "/", StringComparison.Ordinal)) |> HashSet
                else HashSet<string>()
            let failCells =
                if scope = WithCells then
                    List.foldBack (files package) package.files.files.tree []
                    |> List.filter (fun (path, _) -> not (deferredCellFiles.Contains path))
                    |> List.collect (fun (path, _) -> ExpectedFails.cellsOf path)
                else []
            let typerErrors () =
                let states =
                    let seen = HashSet<obj>(HashIdentity.Reference)
                    package :: (Seq.append state.packages_infer.ok.Values state.packages_infer.error.Values |> List.ofSeq)
                    |> List.filter (fun tc -> seen.Add (box tc))
                (try
                    states |> List.collect (fun tc -> List.foldBack (files tc) tc.files.files.tree [])
                    |> List.collect (fun (path, file) -> availableErrors [] file.result |> List.map (located path))
                 with ex -> [$"(could not list the typer's errors: {ex.GetType().Name}: {ex.Message})"])
            let failedAsDeclared =
                if failCells.IsEmpty then false
                else
                    let all = if hasError || not parseErrors.IsEmpty then parseErrors @ typerErrors () else []
                    let unexpected, hit, missed = ExpectedFails.split failCells all
                    hit |> List.iter (fun c -> printfn "expected failure: %s %s (%s \"%s\")" c.file c.name c.code c.text)
                    missed |> List.iter (fun c -> eprintfn "%s:%d: cell %s is marked --fails %s \"%s\" but did not fail that way" c.file c.first c.name c.code c.text)
                    if not missed.IsEmpty then
                        unexpected |> List.iter (eprintfn "%s")
                        failwith $"Expected-fail cells did not fail as declared: {packageDir}"
                    unexpected.IsEmpty
            if (hasError || not parseErrors.IsEmpty) && not failedAsDeclared then
                parseErrors |> List.iter (eprintfn "%s")
                let states =
                    let seen = HashSet<obj>(HashIdentity.Reference)
                    package :: (Seq.append state.packages_infer.ok.Values state.packages_infer.error.Values |> List.ofSeq)
                    |> List.filter (fun tc -> seen.Add (box tc))
                (try
                    states |> List.collect (fun tc -> List.foldBack (files tc) tc.files.files.tree [])
                    |> List.collect (fun (path, file) -> availableErrors [] file.result |> List.map (located path))
                 with ex -> [$"(could not list the typer's errors: {ex.GetType().Name}: {ex.Message})"])
                |> List.iter (eprintfn "%s")
                failwith $"Package typecheck rejected: {packageDir}"
            let exportLiteral = Text.RegularExpressions.Regex("^\\s*export\\s+\"([^\"]+)\"")
            let duplicateExports =
                File.ReadAllLines inputPath
                |> Array.indexed
                |> Array.choose (fun (i, line) -> let m = exportLiteral.Match line in if m.Success then Some (m.Groups.[1].Value, i + 1) else None)
                |> Array.groupBy fst
                |> Array.filter (fun (_, rows) -> rows.Length > 1)
            if duplicateExports.Length > 0 then
                for name, rows in duplicateExports do
                    let first = snd rows.[0]
                    for _, line in rows.[1..] do eprintfn "%s:%d: duplicate export \"%s\" (first at line %d); a Gleam build rejects two exports with one name" inputPath line name first
                failwith $"Duplicate exports in {inputPath}"
            report_infer_warnings package
            if scope = WithCells then
                let deferred =
                    cells_unsafe_files
                    |> Seq.filter (fun kv -> kv.Key.StartsWith (packageDir.TrimEnd '/' + "/", StringComparison.Ordinal))
                    |> Seq.sortBy (fun kv -> kv.Key)
                    |> List.ofSeq
                if not deferred.IsEmpty then
                    let schema = state.packages.[packageDir].schema
                    let scratch = Path.Combine(Path.GetTempPath(), "spiral-check-cells", Guid.NewGuid().ToString "N") |> Path.GetFullPath |> SpiralFileSystem.standardize_path
                    let failures = ResizeArray<string>()
                    select_every_test_entry_under scratch
                    try
                        let mutable current = state
                        deferred |> List.iteri (fun i (KeyValue (file, later)) ->
                            let dir = $"{scratch}/{i}"
                            Directory.CreateDirectory dir |> ignore
                            let copy = $"{dir}/{Path.GetFileName file}"
                            File.Copy(file, copy)
                            let parentDir = (Path.GetDirectoryName(packageDir.TrimEnd('/', '\\')) |> SpiralFileSystem.standardize_path).TrimEnd('/')
                            let leaf (target : string) = Path.GetFileName(target.TrimEnd('/', '\\'))
                            let entry (target : string) =
                                if target.Contains " " then "|" + leaf target
                                elif (Path.GetDirectoryName(target.TrimEnd('/', '\\')) |> SpiralFileSystem.standardize_path).TrimEnd('/') = parentDir then leaf target
                                else Path.GetRelativePath(dir, target).Replace('\\', '/')
                            let setting key value = match value with Some v -> [ $"{key}: {v}" ] | None -> []
                            let manifest =
                                [ yield! setting "edition" schema.edition
                                  yield! setting "dialect" schema.dialect
                                  yield! setting "default-int" schema.defaultInt
                                  yield! setting "default-float" schema.defaultFloat
                                  $"packageDir: {parentDir}"
                                  "packages:"
                                  yield! schema.packages |> List.map (fun p -> "    " + entry (snd p.dir) + (if p.name.IsNone then "-" else ""))
                                  "    " + leaf packageDir + "-"
                                  "modules:"
                                  "    " + Path.GetFileNameWithoutExtension file + (if file.EndsWith ".spir" then "*" else "") ]
                            File.WriteAllText(spiproj_suffix dir, String.concat "\n" manifest + "\n")
                            current <- snd (proj_open (startupParse [|"--port"; "0"|]) current (dir, None))
                            let found = (fst current.package_ids) |> Map.tryFind dir |> Option.bind (fun id -> Map.tryFind id current.packages_infer.ok)
                            let rename (line : string) = line.Replace(copy, file)
                            match found with
                            | Some tc ->
                                let bad, _ = Hopac.run tc.result
                                let lines =
                                    List.foldBack (files tc) tc.files.files.tree []
                                    |> List.collect (fun (path, f) -> let _, _, bundles = f.input in (availableParseErrors [] bundles @ availableErrors [] f.result) |> List.map (located path >> rename))
                                let unexpected, hit, missed = ExpectedFails.split (ExpectedFails.cellsOf file) lines
                                hit |> List.iter (fun c -> printfn "expected failure: %s %s (%s \"%s\")" c.file c.name c.code c.text)
                                missed |> List.iter (fun c -> eprintfn "%s:%d: cell %s is marked --fails %s \"%s\" but did not fail that way" c.file c.first c.name c.code c.text)
                                if not unexpected.IsEmpty || not missed.IsEmpty || (bad && lines.IsEmpty) then
                                    unexpected |> List.iter (eprintfn "%s")
                                    failures.Add file
                            | None ->
                                let reasons =
                                    current.packages |> Map.tryFind dir
                                    |> Option.map (fun v -> List.concat [v.errors_parse; v.errors_modules; v.errors_packages] |> List.map snd |> String.concat " | ")
                                    |> Option.defaultValue "no package state"
                                eprintfn "%s: its cells could not be checked after the package loads: %s [manifest: %s]" file reasons (File.ReadAllText(spiproj_suffix dir).Replace("\n", " / "))
                                failures.Add file
                            printfn "cells checked after the package loads: %s (its tests use %s, which load after it)" file later)
                    finally
                        select_every_test_entry_under packageDir
                        try Directory.Delete(scratch, true) with _ -> ()
                    let rejected = String.concat ", " failures
                    if failures.Count > 0 then failwith $"Cells rejected after the package loads: {rejected}"
            match scope with
            | ModulesOnly -> printfn "checked package %s (parse and type inference only: partial evaluation and test blocks did not run, so a --backend build can still fail)" packageDir
            | WithCells -> printfn "checked package %s with its test cells (parse and type inference of the modules and their ///> cell bodies; this pass does not partially evaluate: add --peval <backends> for that, and a --backend build can still fail)" packageDir
            0
        with error ->
            let rec innermost (e : exn) =
                match e with
                | :? AggregateException as a when a.InnerExceptions.Count = 1 -> innermost a.InnerExceptions.[0]
                | e when not (isNull e.InnerException) -> innermost e.InnerException
                | e -> e
            let cause = innermost error
            eprintfn "%s" (if obj.ReferenceEquals(cause, error) then error.Message else $"{error.Message}: {cause.Message}")
            5

    let private runCheck (scope : CheckScope) inputPath = runCheckWith (Environment.GetEnvironmentVariable "CHECK_REPEAT_FULL" = "1") scope inputPath

    let private checkOptions (flags : string list) =
        let rec read scope timeout peval flags =
            match flags with
            | [] -> Some (scope, defaultArg timeout 600000, peval)
            | "--cells" :: rest when scope = ModulesOnly -> read WithCells timeout peval rest
            | "--peval" :: names :: rest when List.isEmpty peval && not (names.StartsWith "--") ->
                read scope timeout (names.Split ',' |> Array.map (fun s -> s.Trim().ToLowerInvariant()) |> Array.filter ((<>) "") |> List.ofArray) rest
            | "--timeout-ms" :: n :: rest when timeout.IsNone && fst (Int32.TryParse n) && int n > 0 -> read scope (Some (int n)) peval rest
            | _ -> None
        read ModulesOnly None [] flags

    let private applyCheckEdit (edited : string) =
        match checkSessionState with
        | None -> ()
        | Some s ->
            let file = edited |> Path.GetFullPath |> SpiralFileSystem.standardize_path
            let defaultEnv = startupParse [|"--port"; "0"|]
            let env = file_default_env defaultEnv s.packages file
            let text = File.ReadAllText file
            let v =
                match Map.tryFind file s.modules with
                | Some m -> wdiff_module_all env m text
                | None -> wdiff_module_init_all env (is_top_down file) text
            let _, revalidated = proj_revalidate_owner defaultEnv {s with modules = Map.add file v s.modules} file
            checkSessionState <- Some revalidated

    let private startOnCompileStack (work : unit -> 'T) : Threading.Tasks.Task<'T> =
        let completion = Threading.Tasks.TaskCompletionSource<'T>()
        let thread = Threading.Thread((fun () -> try completion.SetResult(work ()) with error -> completion.SetException error), 1 <<< 30)
        thread.IsBackground <- true
        thread.Start()
        completion.Task

    let private sessionCheck (input : string) (edited : string []) =
        let watch = Diagnostics.Stopwatch.StartNew()
        let captured = new StringWriter()
        let previous = Console.Error
        Console.SetError captured
        let code =
            try (startOnCompileStack (fun () -> (for path in edited do applyCheckEdit path); runCheckWith true ModulesOnly input)).Result
            finally Console.SetError previous
        let lines = captured.ToString().Split([|'\n'|], StringSplitOptions.RemoveEmptyEntries) |> Array.map (fun line -> line.TrimEnd '\r')
        lines, code, watch.ElapsedMilliseconds

    let private checkParentVariable = "SPIRAL_CHECK_PARENT_PID"

    let private watchCheckParent () =
        match Environment.GetEnvironmentVariable checkParentVariable with
        | null | "" -> ()
        | text ->
            match Int32.TryParse text with
            | true, pid ->
                let parent = try Some (Diagnostics.Process.GetProcessById pid) with _ -> None
                let watch () =
                    match parent with
                    | Some p -> p.WaitForExit(); exit 6
                    | None -> exit 6
                let watcher = Threading.Thread(Threading.ThreadStart watch)
                watcher.IsBackground <- true
                watcher.Start()
            | _ -> ()

    let private lowMemoryCheck () : int option =
        let opted = Environment.GetEnvironmentVariable "SPIRAL_CHECK_GC" <> "0"
        let child = not (String.IsNullOrEmpty (Environment.GetEnvironmentVariable checkParentVariable))
        if not opted || child || not Runtime.GCSettings.IsServerGC then None
        else
            let host = Environment.ProcessPath
            let args = Environment.GetCommandLineArgs()
            let args = if Path.GetFileNameWithoutExtension host = "dotnet" then args else args.[1..]
            let start = Diagnostics.ProcessStartInfo(host)
            for a in args do start.ArgumentList.Add a
            start.UseShellExecute <- false
            start.Environment.[checkParentVariable] <- string Environment.ProcessId
            if not (start.Environment.ContainsKey "DOTNET_GCHeapCount") then start.Environment.["DOTNET_GCHeapCount"] <- "1"
            if not (start.Environment.ContainsKey "DOTNET_GCConserveMemory") then start.Environment.["DOTNET_GCConserveMemory"] <- "9"
            try
                use p = Diagnostics.Process.Start start
                p.WaitForExit()
                Some p.ExitCode
            with _ -> None

    let private runAttestationBounded (label : string) timeoutMs work =
        let mutable result = 5
        let thread = Threading.Thread(Threading.ThreadStart(fun () ->
            try result <- work ()
            with error -> eprintfn "%s" error.Message), 64 * 1024 * 1024)
        thread.IsBackground <- true
        thread.Start()
        if thread.Join(timeoutMs : int) then result
        else
            eprintfn "%s timed out after %d ms (pass --timeout-ms N to raise the bound)" label timeoutMs
            3

    let private runPlanIr inputPath outputPath =
        let generatedPath = temporaryAttestationPath ".rs"
        let server = new_server<Job<unit>, obj, string option, Job<unit>, unit> ()
        let router = DiagnosticRouter()
        let revisions = SourceRevisionStore()
        let cache = CompilationCache(false)
        startDiagnosticPump server.errors router
        try
            try
                match compileOne server.supervisor router revisions cache server.job_val "Rust" inputPath generatedPath with
                | Error message -> eprintfn "%s" message; 5
                | Ok _ ->
                    let manifest = lowerPlanIrManifest (File.ReadAllText generatedPath)
                    let parent = Path.GetDirectoryName(Path.GetFullPath outputPath)
                    if not (String.IsNullOrWhiteSpace parent) then Directory.CreateDirectory parent |> ignore
                    File.WriteAllText(outputPath, manifest, UTF8Encoding(false))
                    printfn "compiled canonical plan IR %s -> %s" inputPath outputPath
                    0
            with error ->
                eprintfn "%s" error.Message
                5
        finally
            deleteAttestationArtifacts generatedPath

    let private cleanProtocolText (value : string) =
        value.Replace('\t', ' ').Replace('\r', ' ').Replace('\n', ' ')

    let private backendOfOutput (output : string) =
        match Path.GetExtension(output).ToLowerInvariant() with
        | ".fsx" | ".fs" -> "Fsharp"
        | ".c" -> "C"
        | ".rs" -> "Rust"
        | ".pas" | ".dpr" -> "Pascal"
        | ".zig" -> "Zig"
        | ".wat" -> "Wasm"
        | ".wgsl" -> "Wgsl"
        | ".futil" -> "Calyx"
        | ".kt" -> "Kotlin"
        | ".swift" -> "Swift"
        | ".qasm" -> "OpenQasm"
        | ".ebpf" -> "Ebpf"
        | ".lean" -> "Lean"
        | ".bend" -> "Bend"
        | ".py" -> "Python + Cuda"
        | ".cpp" -> "Cpp + Cuda"
        | ".lua" -> "Lua"
        | ".gleam" -> "Gleam"
        | ".ts" | ".mts" -> "TypeScript"
        | other -> failwith $"cannot infer a backend from output extension '{other}'; pass --backend"

    let private stallDetail () =
        ""

    let private spiralRowString = Text.RegularExpressions.Regex("\"((?:[^\"\\\\]|\\\\.)*)\"", Text.RegularExpressions.RegexOptions.Compiled)
    let private spiralUnescape = Text.RegularExpressions.Regex(@"\\(.)", Text.RegularExpressions.RegexOptions.Compiled)
    let private spiralStrings (text : string) = spiralRowString.Matches text |> Seq.map (fun m -> spiralUnescape.Replace(m.Groups.[1].Value, "$1")) |> Seq.toArray
    let private spiralQuote (text : string) = "\"" + text.Replace("\\", "\\\\").Replace("\"", "\\\"") + "\""
    let private batchResultModel =
        "///- --no-respell\nunion batch_result_row =\n    | BatchResultRow :: string * string * string * string -> batch_result_row\n\ninl batch_result_row_columns () : list string = [\"id\"; \"status\"; \"ms\"; \"detail\"]\n\n"

    let private batchJobs (jobsPath : string) : string [] [] =
        if jobsPath.EndsWith(".spi", StringComparison.Ordinal) then
            let lines = File.ReadAllLines jobsPath
            let columns =
                match lines |> Array.tryFind (fun line -> line.StartsWith("inl batch_job_row_columns () : list string = [", StringComparison.Ordinal)) with
                | Some line -> spiralStrings line
                | None -> failwith $"--batch: {jobsPath} has no batch_job_row_columns line"
            let at (name : string) = columns |> Array.tryFindIndex (fun column -> column = name) |> Option.defaultValue -1
            let order = [| at "id"; at "backend"; at "input"; at "output"; at "timeout_ms" |]
            if order |> Array.take 4 |> Array.exists (fun i -> i < 0) then failwith $"--batch: {jobsPath} lacks one of the columns id, backend, input, output"
            lines
            |> Array.filter (fun line -> line.StartsWith("inl batch_job_row_", StringComparison.Ordinal) && line.Contains " = BatchJobRow (")
            |> Array.map (fun line ->
                let values = spiralStrings (line.Substring(line.IndexOf " = BatchJobRow ("))
                order |> Array.map (fun i -> if i >= 0 && i < values.Length then values.[i] else ""))
        else
            File.ReadAllLines jobsPath
            |> Array.filter (fun line -> not (String.IsNullOrWhiteSpace line) && not (line.StartsWith "#"))
            |> Array.map (fun line -> line.Split('\t'))

    let private runBatch (jobsPath : string) (resultsPath : string) (timeoutMs : int) =
        let server = new_server<Job<unit>, obj, string option, Job<unit>, unit> ()
        let router = DiagnosticRouter()
        let revisions = SourceRevisionStore()
        startDiagnosticPump server.errors router
        let jobs = batchJobs jobsPath
        let cache = CompilationCache(jobs.Length > 1)
        let spiResults = resultsPath.EndsWith(".spi", StringComparison.Ordinal)
        let resultsExist = File.Exists resultsPath && FileInfo(resultsPath).Length > 0L
        let priorRows =
            if spiResults && resultsExist then
                File.ReadLines resultsPath
                |> Seq.filter (fun line -> line.StartsWith("inl batch_result_row_", StringComparison.Ordinal) && line.Contains " = BatchResultRow (")
                |> Seq.length
            else 0
        let written = ref priorRows
        use results = new StreamWriter(resultsPath, true, UTF8Encoding(false))
        results.AutoFlush <- true
        if spiResults && not resultsExist then results.Write batchResultModel
        let writeResult (fields : string []) =
            if spiResults then
                let quoted = fields |> Array.map spiralQuote |> String.concat ", "
                results.WriteLine($"inl batch_result_row_{written.Value} () = BatchResultRow ({quoted})")
                written.Value <- written.Value + 1
            else results.WriteLine(String.concat "\t" fields)
        let recycleAfterError = String.Equals(Environment.GetEnvironmentVariable "SPIRAL_BATCH_RECYCLE_AFTER_ERROR", "1", StringComparison.Ordinal)
        let recycleRssMb = match Int64.TryParse(Environment.GetEnvironmentVariable "SPIRAL_BATCH_RECYCLE_RSS_MB") with | true, n when n > 0L -> n | _ -> 0L
        let mutable exitCode = 0
        let mutable index = 0
        let mutable timedOut = false
        let mutable recycle = false
        let mutable failureDeferredToFreshProcess = false
        while not timedOut && not recycle && index < jobs.Length do
            let fields = jobs.[index]
            let id, backend, input, output = fields.[0], fields.[1], fields.[2], fields.[3]
            let jobTimeoutMs = if fields.Length >= 5 && not (String.IsNullOrWhiteSpace fields.[4]) then int fields.[4] else timeoutMs
            let failureMayComeFromEarlierBuild = recycleAfterError && index > 0
            let recordFailure (fields : string []) =
                recycle <- recycleAfterError
                if failureMayComeFromEarlierBuild then failureDeferredToFreshProcess <- true
                else writeResult fields
            let stopwatch = Diagnostics.Stopwatch.StartNew()
            let work = startOnCompileStack (fun () -> compileOne server.supervisor router revisions cache server.job_val backend input output)
            try
                if work.Wait jobTimeoutMs then
                    match work.Result with
                    | Ok (bytes, binding, revisionMode) ->
                        writeResult [| id; "ok"; string stopwatch.ElapsedMilliseconds; $"bytes={bytes} entry={binding} revision={revisionMode}" |]
                    | Error message ->
                        exitCode <- 1
                        recordFailure [| id; "error"; string stopwatch.ElapsedMilliseconds; cleanProtocolText message |]
                elif failureMayComeFromEarlierBuild then
                    recordFailure [||]
                else
                    exitCode <- 3
                    timedOut <- true
                    writeResult [| id; "timeout"; string stopwatch.ElapsedMilliseconds; $"no result within {jobTimeoutMs} ms{stallDetail ()}" |]
            with error ->
                exitCode <- 1
                recordFailure [| id; "error"; string stopwatch.ElapsedMilliseconds; cleanProtocolText error.Message |]
            if not failureDeferredToFreshProcess then index <- index + 1
            if recycleRssMb > 0L && not timedOut && index < jobs.Length then
                use self = Diagnostics.Process.GetCurrentProcess()
                if self.WorkingSet64 / 1048576L > recycleRssMb then recycle <- true
        if recycle && index < jobs.Length then 4 else exitCode

    let private isCommentToken (_, token) = match token with TokComment _ -> true | _ -> false

    let private sourceBlocks (text : string) =
        let text = text.Replace("\r\n", "\n")
        let lines = text.Split '\n'
        let state = wdiff_tokenizer_all wdiff_tokenizer_init text
        let lineAt row = if row < lines.Length then lines.[row] else ""
        let sourceOf row (range : TokenizerRange) =
            let line = lineAt row
            if range.nearTo <= line.Length then line.Substring(range.from, range.nearTo - range.from) else ""
        let isBodyContent row (line : seq<LineToken>) =
            let textRow = lineAt row
            let trimmed = textRow.TrimStart()
            let opensInComment = row > 0 && row - 1 < state.lines_state.Length && state.lines_state.[row - 1].comment_depth > 0
            let commentRow = trimmed.StartsWith "//" || trimmed.StartsWith "(*" || opensInComment
            if Seq.isEmpty line then not (String.IsNullOrWhiteSpace textRow || commentRow) else line |> Seq.exists (isCommentToken >> not)
        let blocks =
            [ for block in state.blocks do
                let blockRows = block.block |> Seq.toArray
                let lastRow = block.offset + blockRows.Length - 1
                match blockRows |> Array.tryFindIndex (fun line -> line |> Seq.exists (isCommentToken >> not)) with
                | Some i ->
                    let headerRow = block.offset + i
                    let lastContent =
                        blockRows |> Array.mapi (fun j line -> j, line) |> Array.filter (fun (j, line) -> j > i && isBodyContent (block.offset + j) line)
                        |> Array.tryLast |> Option.map (fun (j, _) -> block.offset + j) |> Option.defaultValue headerRow
                    let statement = blockRows.[i] |> Seq.filter (isCommentToken >> not) |> Seq.toArray
                    yield {| firstRow = block.offset; headerRow = Some headerRow; lastContent = lastContent; lastRow = lastRow; statement = statement |}
                | None -> yield {| firstRow = block.offset; headerRow = None; lastContent = lastRow; lastRow = lastRow; statement = [||] |} ]
        blocks, lineAt, sourceOf, state.errors.Length

    let private testBlockRows (text : string) =
        let blocks, lineAt, sourceOf, tokenizerErrors = sourceBlocks text
        let rows =
            [ for block in blocks do
                match block.headerRow with
                | Some headerRow ->
                    match block.statement.[0] with
                    | _, TokVar ("test", _) ->
                        let name = if block.statement.Length > 1 then sourceOf headerRow (fst block.statement.[1]) else ""
                        yield $"{name}\t{headerRow + 1}\t{headerRow + 2}\t{block.lastContent + 1}\t{lineAt headerRow}"
                    | _ -> ()
                | None -> () ]
        rows, tokenizerErrors

    let private sourceBlockRows (text : string) =
        let blocks, lineAt, _, tokenizerErrors = sourceBlocks text
        let rows =
            [ for block in blocks do
                match block.headerRow with
                | Some headerRow -> yield $"{block.firstRow + 1}\t{headerRow + 1}\t{block.lastContent + 1}\t{block.lastRow + 1}\t{lineAt headerRow}"
                | None -> yield $"{block.firstRow + 1}\t0\t0\t{block.lastRow + 1}\t" ]
        rows, tokenizerErrors

    let private stalledReply (stallSeconds : int) (progressMs : float) =
        $"spiral-session\terror\t{Environment.ProcessId}\tcompiler stalled: {int progressMs} ms CPU in {stallSeconds} s with a compile outstanding"

    let private watchStall (stallSeconds : int) (writer : StreamWriter) (compile : unit -> unit) =
        if stallSeconds <= 0 then (startOnCompileStack compile).GetAwaiter().GetResult()
        else
            let finished = new Threading.ManualResetEventSlim(false)
            let watch () =
                use me = Diagnostics.Process.GetCurrentProcess()
                let window = Diagnostics.Stopwatch.StartNew()
                let mutable cpuAtWindowStart = me.TotalProcessorTime.TotalMilliseconds
                while not (finished.Wait 1000) do
                    if window.Elapsed.TotalSeconds >= float stallSeconds then
                        me.Refresh()
                        let cpu = me.TotalProcessorTime.TotalMilliseconds
                        let progressMs = cpu - cpuAtWindowStart
                        if progressMs < float (stallSeconds * 10) then
                            try writer.WriteLine(stalledReply stallSeconds progressMs); writer.Flush() with _ -> ()
                            exit 6
                        cpuAtWindowStart <- cpu
                        window.Restart()
            let watchdog = Threading.Thread(Threading.ThreadStart watch)
            watchdog.IsBackground <- true
            watchdog.Start()
            try (startOnCompileStack compile).GetAwaiter().GetResult() finally finished.Set()

    let private serveSessions (accept : unit -> Socket) (stallSeconds : int) (cleanup : string list) =
        let server = new_server<Job<unit>, obj, string option, Job<unit>, unit> ()
        let router = DiagnosticRouter()
        let revisions = SourceRevisionStore()
        let cache = CompilationCache(true)
        startDiagnosticPump server.errors router
        let lastActive = ref DateTime.UtcNow
        let busy = ref false
        match Int32.TryParse(Environment.GetEnvironmentVariable "SPIRAL_SERVER_IDLE_EXIT_SECONDS") with
        | true, idleSeconds when idleSeconds > 0 ->
            let watch () =
                while true do
                    Threading.Thread.Sleep 5000
                    if not busy.Value && (DateTime.UtcNow - lastActive.Value).TotalSeconds > float idleSeconds then
                        for path in cleanup do try File.Delete path with _ -> ()
                        exit 0
            let watcher = Threading.Thread(Threading.ThreadStart watch)
            watcher.IsBackground <- true
            watcher.Start()
        | _ -> ()
        let mutable running = true
        while running do
            use client = accept ()
            busy.Value <- true
            use stream = new NetworkStream(client, true)
            use reader = new StreamReader(stream, UTF8Encoding(false), false, 4096, true)
            use writer = new StreamWriter(stream, UTF8Encoding(false), 4096, true)
            writer.AutoFlush <- true
            match reader.ReadLine() with
            | null -> ()
            | line ->
                let fields, wantWarnings =
                    let all = line.Split('\t')
                    if all.Length > 1 && all.[all.Length - 1] = "warnings" then all.[.. all.Length - 2], true else all, false
                if fields.Length = 1 && fields.[0] = "quit" then
                    writer.WriteLine($"spiral-session\tquit\t{Environment.ProcessId}")
                    running <- false
                elif fields.Length >= 2 && fields.[0] = "check" then
                    match fields.[1 ..] |> Array.tryFind (File.Exists >> not) with
                    | Some missing -> writer.WriteLine($"spiral-session\terror\t{Environment.ProcessId}\tno such file {cleanProtocolText missing}")
                    | None ->
                        let lines, code, ms = sessionCheck fields.[1] fields.[2 ..]
                        lines |> Array.iter (cleanProtocolText >> writer.WriteLine)
                        writer.WriteLine($"spiral-session\tcheck\t{Environment.ProcessId}\t{code}\t{ms}\t{lines.Length}")
                elif fields.Length = 2 && fields.[0] = "test-blocks" then
                    if File.Exists fields.[1] then
                        let rows, tokenizerErrors = testBlockRows (File.ReadAllText fields.[1])
                        rows |> List.iter writer.WriteLine
                        writer.WriteLine($"spiral-session\ttest-blocks\t{Environment.ProcessId}\t{rows.Length}\t{tokenizerErrors}")
                    else
                        writer.WriteLine($"spiral-session\terror\t{Environment.ProcessId}\tno such file {cleanProtocolText fields.[1]}")
                elif fields.Length = 2 && fields.[0] = "source-blocks" then
                    if File.Exists fields.[1] then
                        let rows, tokenizerErrors = sourceBlockRows (File.ReadAllText fields.[1])
                        rows |> List.iter writer.WriteLine
                        writer.WriteLine($"spiral-session\tsource-blocks\t{Environment.ProcessId}\t{rows.Length}\t{tokenizerErrors}")
                    else
                        writer.WriteLine($"spiral-session\terror\t{Environment.ProcessId}\tno such file {cleanProtocolText fields.[1]}")
                elif (fields.Length = 3 || fields.Length = 4 || (fields.Length = 6 && fields.[4] = "test")) && fields.[0] = "compile" then
                    let backend, input, output =
                        if fields.Length >= 4 then fields.[1], fields.[2], fields.[3]
                        else "Fsharp", fields.[1], fields.[2]
                    let testEntry = if fields.Length = 6 then Some fields.[5] else None
                    watchStall stallSeconds writer (fun () ->
                        let captured = new StringWriter()
                        let previousError = Console.Error
                        if wantWarnings then Console.SetError(TextWriter.Synchronized captured)
                        let result =
                            BuildPhaseTiming.reset ()
                            try compileTestEntry server.supervisor router revisions cache server.job_val backend input output testEntry
                            finally if wantWarnings then Console.SetError previousError
                        if wantWarnings then
                            for text in captured.ToString().Split('\n') do
                                let text = text.TrimEnd()
                                if text.StartsWith "warning:" then writer.WriteLine($"spiral-session\twarning\t{cleanProtocolText text}")
                        match result with
                        | Ok (bytes, binding, revisionMode) ->
                            writer.WriteLine($"spiral-session\tok\t{Environment.ProcessId}\t{bytes}\t{binding}\t{revisionMode}\t{backend}\t{BuildPhaseTiming.peval_ms.Value}\t{BuildPhaseTiming.codegen_ms.Value}")
                        | Error message ->
                            writer.WriteLine($"spiral-session\terror\t{Environment.ProcessId}\t{cleanProtocolText message}"))
                else
                    writer.WriteLine($"spiral-session\terror\t{Environment.ProcessId}\tinvalid request")
            lastActive.Value <- DateTime.UtcNow
            busy.Value <- false
        0

    let private sessionPaths (socketPath : string) =
        let socketPath = Path.GetFullPath socketPath
        let parent = Path.GetDirectoryName socketPath
        if not (String.IsNullOrWhiteSpace parent) then Directory.CreateDirectory parent |> ignore
        if File.Exists socketPath then File.Delete socketPath
        socketPath, socketPath + ".pid"

    // SPIRAL_SERVER_PARENT_PID ends the server with its parent; SPIRAL_SERVER_IDLE_EXIT_SECONDS (serveSessions) ends it
    // after that many seconds with no session, so a server whose client died without a parent watch still goes away.
    let private exitWithParent (paths : string list) =
        match Environment.GetEnvironmentVariable "SPIRAL_SERVER_PARENT_PID" with
        | null | "" -> ()
        | text ->
            match Int32.TryParse text with
            | false, _ -> eprintfn "SPIRAL_SERVER_PARENT_PID must be a process id, got %s; the server keeps running without a parent watch" text
            | true, pid ->
                let parent = try Some (Diagnostics.Process.GetProcessById pid) with _ -> None
                let watch () =
                    parent |> Option.iter (fun p -> p.WaitForExit())
                    for path in paths do try File.Delete path with _ -> ()
                    exit 0
                let watcher = Threading.Thread(Threading.ThreadStart watch)
                watcher.IsBackground <- true
                watcher.Start()
    let private runServer socketPath _initialInput =
        let socketPath, pidPath = sessionPaths socketPath
        use listener = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.Unspecified)
        listener.Bind(UnixDomainSocketEndPoint(socketPath))
        listener.Listen(128)
        File.WriteAllText(pidPath, Environment.ProcessId.ToString())
        printfn "spiral-session-ready socket=%s pid=%d" socketPath Environment.ProcessId
        Console.Out.Flush()
        exitWithParent [socketPath; pidPath]
        try serveSessions listener.Accept 0 [socketPath; pidPath]
        finally
            try File.Delete socketPath with _ -> ()
            try File.Delete pidPath with _ -> ()

    let private runTcpServer socketPath (stallSeconds : int) =
        let socketPath, pidPath = sessionPaths socketPath
        let portPath = socketPath + ".bridge"
        let address, requestedPort =
            match Environment.GetEnvironmentVariable "SPIRAL_SERVER_BIND" with
            | null | "" -> Net.IPAddress.Loopback, 0
            | bind ->
                match (if bind.Contains "]:" || (bind.IndexOf ':' > 0 && bind.IndexOf ':' = bind.LastIndexOf ':') then Net.IPEndPoint.TryParse bind else (false, null)) with
                | true, endpoint -> endpoint.Address, endpoint.Port
                | _ -> failwithf "SPIRAL_SERVER_BIND must be address:port (e.g. 0.0.0.0:7470), got %s" bind
        let listener = TcpListener(address, requestedPort)
        listener.Start()
        let port = (listener.LocalEndpoint :?> Net.IPEndPoint).Port
        File.WriteAllText(pidPath, Environment.ProcessId.ToString())
        File.WriteAllText(portPath, string port)
        printfn "spiral-session-ready port=%d pid=%d" port Environment.ProcessId
        Console.Out.Flush()
        exitWithParent [pidPath; portPath]
        try serveSessions (fun () -> let client = listener.AcceptSocket() in client.NoDelay <- true; client) stallSeconds [pidPath; portPath]
        finally
            try listener.Stop() with _ -> ()
            try File.Delete pidPath with _ -> ()
            try File.Delete portPath with _ -> ()

    let private hopacWorkerStackBytes = 256 <<< 20

    let private configureHopacFromEnvironment () =
        Scheduler.Global.setCreate { Scheduler.Create.Def with MaxStackSize = Some hopacWorkerStackBytes }

    let private runTestBlocks (path : string) (output : string) =
        if not (File.Exists path) then
            eprintfn "test-blocks: no such file %s" path
            2
        else
            let rows, tokenizerErrors = testBlockRows (File.ReadAllText path)
            if output = "-" then rows |> List.iter (printfn "%s")
            else File.WriteAllText(output, rows |> List.map (fun row -> row + "\n") |> String.concat "", UTF8Encoding(false))
            eprintfn "test-blocks ok file=%s blocks=%d tokenizer_errors=%d" path rows.Length tokenizerErrors
            0

    let private runSourceBlocks (output : string) (inputs : string []) =
        match inputs |> Array.tryFind (File.Exists >> not) with
        | Some missing ->
            eprintfn "source-blocks: no such file %s" missing
            2
        | None ->
            let perInput = inputs |> Array.map (fun path -> sourceBlockRows (File.ReadAllText path))
            let rows = perInput |> Array.mapi (fun index (inputRows, _) -> inputRows |> List.map (fun row -> $"{index + 1}\t{row}")) |> List.concat
            if output = "-" then rows |> List.iter (printfn "%s")
            else File.WriteAllText(output, rows |> List.map (fun row -> row + "\n") |> String.concat "", UTF8Encoding(false))
            eprintfn "source-blocks ok files=%d blocks=%d tokenizer_errors=%d" inputs.Length rows.Length (perInput |> Array.sumBy snd)
            0

    let private parseBuildFileArgs (argv : string []) =
        let positional = ResizeArray<string>()
        let mutable timeoutMs = 60 * 60 * 1000
        let mutable exitOnError = false
        let mutable error = None
        let mutable i = 1
        while error.IsNone && i < argv.Length do
            match argv.[i] with
            | "--build-file" | "build-file" -> i <- i + 1
            | "--exit-on-error" -> exitOnError <- true; i <- i + 1
            | "--timeout" | "--timeout-ms" when i + 1 < argv.Length ->
                (match Int32.TryParse argv.[i + 1] with
                 | true, ms when ms > 0 -> timeoutMs <- ms; i <- i + 2
                 | _ -> error <- Some $"{argv.[i]} must be a positive 32-bit integer")
            | "--spi-path" | "-s" when i + 1 < argv.Length -> positional.Add argv.[i + 1]; i <- i + 2
            | x when x.StartsWith "-" -> error <- Some $"unknown option {x}"
            | x -> positional.Add x; i <- i + 1
        match error with
        | Some e -> Error e
        | None ->
            try
                if argv.[0] = "fsharp" then
                    if positional.Count = 0 then Error "fsharp: no input .spi"
                    else Ok ([ for x in positional -> "Fsharp", x, Path.ChangeExtension(x, ".fsx") ], timeoutMs, exitOnError)
                elif positional.Count = 0 || positional.Count % 2 <> 0 then Error "build-file: expected IN OUT pairs"
                else Ok ([ for k in 0 .. 2 .. positional.Count - 1 -> backendOfOutput positional.[k + 1], positional.[k], positional.[k + 1] ], timeoutMs, exitOnError)
            with e -> Error e.Message

    let private runBuildFiles (jobs : (string * string * string) list) (timeoutMs : int) (exitOnError : bool) =
        let mutable result = 5
        let work () =
            let server = new_server<Job<unit>, obj, string option, Job<unit>, unit> ()
            let router = DiagnosticRouter()
            let revisions = SourceRevisionStore()
            let cache = CompilationCache(List.length jobs > 1)
            startDiagnosticPump server.errors router
            let mutable failed = 0
            for backend, input, output in jobs do
                if not (exitOnError && failed > 0) then
                    match compileOne server.supervisor router revisions cache server.job_val backend input output with
                    | Ok (bytes, binding, revisionMode) ->
                        printfn "compiled %s -> %s (%s, %d bytes, entry=%s, revision=%s, pid=%d)" input output backend bytes binding revisionMode Environment.ProcessId
                    | Error message ->
                        eprintfn "%s" message
                        failed <- failed + 1
            result <- if failed = 0 then 0 else 5
        let thread = Threading.Thread(Threading.ThreadStart(fun () -> try work () with error -> eprintfn "%s" error.Message), 64 * 1024 * 1024)
        thread.IsBackground <- true
        thread.Start()
        if thread.Join timeoutMs then exit result
        else
            eprintfn "build-file timed out after %d ms" timeoutMs
            exit 3

    let private defaultTypeFlags =
        [ "--default-int", "SPIRAL_DEFAULT_INT", [ "i8"; "i16"; "i32"; "i64"; "u8"; "u16"; "u32"; "u64" ]
          "--default-float", "SPIRAL_DEFAULT_FLOAT", [ "f32"; "f64" ]
          "--edition", "SPIRAL_EDITION", [ "2"; "3" ]
          "--dialect", "SPIRAL_DIALECT", [ "i574n"; "upstream" ] ]

    let private packageDefaultFields =
        [ "default-int", "SPIRAL_DEFAULT_INT", [ "i8"; "i16"; "i32"; "i64"; "u8"; "u16"; "u32"; "u64" ]
          "default-float", "SPIRAL_DEFAULT_FLOAT", [ "f32"; "f64" ] ]

    let private applyPackageDefaults (input : string) : Result<unit, string> =
        let rec nearest (dir : DirectoryInfo) =
            if isNull dir then None
            else
                let candidate = spiproj_suffix dir.FullName
                if File.Exists candidate then Some candidate else nearest dir.Parent
        match nearest (DirectoryInfo (Path.GetDirectoryName (Path.GetFullPath input))) with
        | None -> Ok ()
        | Some project ->
            match config (File.ReadAllText project) with
            | Error _ -> Ok ()
            | Ok raw ->
                let declared = [ raw.defaultInt; raw.defaultFloat ]
                List.zip packageDefaultFields declared
                |> List.fold (fun state ((field, _, allowed), value) ->
                    match state, value with
                    | Error _, _ | _, None -> state
                    | Ok (), Some (_, text) when not (List.contains text allowed) ->
                        Error $"""{project}: {field} expects one of {String.concat ", " allowed}, got '{text}'"""
                    | Ok (), Some _ -> Ok ()) (Ok ())

    let private takeDefaultTypeFlags (argv : string []) : Result<string [], string> =
        let flagOf (text : string) = defaultTypeFlags |> List.tryFind (fun (name, _, _) -> name = text)
        let dialectOfEdition (value : string) = if value = "2" then "upstream" else "i574n"
        match Environment.GetEnvironmentVariable "SPIRAL_EDITION", Environment.GetEnvironmentVariable "SPIRAL_DIALECT" with
        | edition, dialect when not (String.IsNullOrEmpty edition) && String.IsNullOrEmpty dialect ->
            eprintfn "spiral: SPIRAL_EDITION is deprecated; set SPIRAL_DIALECT=%s instead" (dialectOfEdition edition)
        | _ -> ()
        let rec go (rest : string list) (kept : string list) =
            match rest with
            | flag :: value :: tail when (flagOf flag).IsSome ->
                let name, variable, allowed = (flagOf flag).Value
                if List.contains value allowed then
                    if name = "--edition" then eprintfn "spiral: --edition is deprecated; use --dialect %s instead" (dialectOfEdition value)
                    Environment.SetEnvironmentVariable(variable, value)
                    go tail kept
                else Error $"""{name} expects one of {String.concat ", " allowed}, got '{value}'"""
            | [ flag ] when (flagOf flag).IsSome -> Error $"{flag} needs a value"
            | head :: tail -> go tail (head :: kept)
            | [] -> Ok (List.rev kept |> Array.ofList)
        go (List.ofArray argv) []

    let reexecWithGen0Budget (rawArgv : string []) =
        let reexec = Environment.GetEnvironmentVariable "SPIRAL_GEN0_REEXEC"
        let longLived = rawArgv |> Array.exists (fun arg -> arg = "--server" || arg = "--server-tcp" || arg = "--batch" || arg = "build-file")
        if not longLived || not (String.IsNullOrEmpty (Environment.GetEnvironmentVariable "DOTNET_GCgen0size")) || reexec = "0" then None
        else
            let hostPath = Environment.ProcessPath
            let start = Diagnostics.ProcessStartInfo(hostPath, UseShellExecute = false)
            if Path.GetFileNameWithoutExtension(hostPath).Equals("dotnet", StringComparison.OrdinalIgnoreCase) then
                start.ArgumentList.Add(Reflection.Assembly.GetEntryAssembly().Location)
            for arg in rawArgv do start.ArgumentList.Add arg
            start.Environment.["DOTNET_GCgen0size"] <- "0x4000000"
            use child = Diagnostics.Process.Start start
            child.WaitForExit()
            Some child.ExitCode

    let private pevalBackendNames =
        Map.ofList [ "rust", ("Rust", ".rs"); "gleam", ("Gleam", ".gleam"); "typescript", ("TypeScript", ".ts"); "fsharp", ("Fsharp", ".fsx")
                     "c", ("C", ".c"); "lua", ("Lua", ".lua"); "wasm", ("Wasm", ".wat"); "python", ("Python + Cuda", ".py"); "cpp", ("Cpp + Cuda", ".cpp") ]

    let private pevalCellsOf (text : string) =
        let cellHeader = Regex("^:#\\s+([A-Za-z_][A-Za-z0-9_']*)\\s*=\\s*$")
        let targetLine = Regex("^///>\\s+([a-z]+)")
        let targets = ref []
        [ for index, line in text.Replace("\r\n", "\n").Split '\n' |> Array.indexed do
            let target = targetLine.Match line
            if target.Success then targets.Value <- targets.Value @ [ target.Groups.[1].Value ]
            else
                let header = cellHeader.Match line
                if header.Success && not targets.Value.IsEmpty then yield header.Groups.[1].Value, index + 1, targets.Value
                if line.Trim() <> "" then targets.Value <- [] ]

    let private prunedPackageDirs = set [ "target"; "deps"; ".git"; "node_modules" ]

    let rec private packageSources (directory : string) : string seq =
        seq {
            yield! Directory.EnumerateFiles(directory, "*.spi")
            for sub in Directory.EnumerateDirectories directory do
                if not (prunedPackageDirs.Contains(Path.GetFileName sub)) && not (File.Exists(Path.Combine(sub, ".spiignore"))) then
                    yield! packageSources sub
        }
    let private runPevalCells (backends : string list) (inputPath : string) =
        let inputPath = inputPath |> Path.GetFullPath |> SpiralFileSystem.standardize_path
        let rec owner (directory : DirectoryInfo) =
            if isNull directory then None
            else
                let candidate = directory.FullName |> SpiralFileSystem.standardize_path
                if File.Exists(spiproj_suffix candidate) then Some candidate else owner directory.Parent
        match backends |> List.filter (fun b -> not (pevalBackendNames.ContainsKey b)), owner (Directory.GetParent inputPath) with
        | unknown :: _, _ ->
            eprintfn "--peval: unknown backend '%s' (known: %s)" unknown (pevalBackendNames |> Map.keys |> String.concat ",")
            2
        | [], None ->
            eprintfn "--peval: no package.spiproj above %s" inputPath
            2
        | [], Some packageDir ->
            match applyPackageDefaults inputPath with
            | Error message ->
                eprintfn "%s" message
                2
            | Ok () ->
                Environment.SetEnvironmentVariable("SPIRAL_SHARED_TEST_ENTRIES", null)
                let files =
                    packageSources packageDir
                    |> Seq.map (Path.GetFullPath >> SpiralFileSystem.standardize_path)
                    |> Seq.filter (fun file -> owner (Directory.GetParent file) = Some packageDir)
                    |> Seq.sort
                    |> List.ofSeq
                let server = new_server<Job<unit>, obj, string option, Job<unit>, unit> ()
                let router = DiagnosticRouter()
                let revisions = SourceRevisionStore()
                let cache = CompilationCache(false)
                startDiagnosticPump server.errors router
                let scratch = Path.Combine(Path.GetTempPath(), "spiral-check-peval", Guid.NewGuid().ToString "N")
                Directory.CreateDirectory scratch |> ignore
                let failures = ResizeArray<string>()
                let mutable built = 0
                try
                    for file in files do
                        for name, line, targets in pevalCellsOf (File.ReadAllText file) do
                            for target in targets |> List.distinct |> List.filter (fun t -> List.contains t backends) do
                                let backend, extension = pevalBackendNames.[target]
                                let output = Path.Combine(scratch, $"{built}-{name}{extension}")
                                let result = ref (Error "compile thread did not finish")
                                let worker = Threading.Thread((fun () -> result.Value <- compileTestEntry server.supervisor router revisions cache server.job_val backend file output (Some name)), 1 <<< 30)
                                worker.Start()
                                worker.Join()
                                built <- built + 1
                                match result.Value with
                                | Ok _ -> ()
                                | Error message -> failures.Add $"{file}:{line}: peval {backend} {name}: {(message.Split '\n').[0]}"
                finally
                    try Directory.Delete(scratch, true) with _ -> ()
                failures |> Seq.iter (eprintfn "%s")
                printfn "peval-checked cells %d backends %s failed %d (partial evaluation and codegen ran; no native build or run)" built (String.concat "," backends) failures.Count
                if failures.Count > 0 then 5 else 0

    let mainBody rawArgv =
        let defaultTypeFlagsResult = takeDefaultTypeFlags rawArgv
        let argv = match defaultTypeFlagsResult with Ok kept -> kept | Error _ -> rawArgv
        let cliTestEntry, argv =
            match Array.tryFindIndex ((=) "--test") argv with
            | Some i when i + 1 < argv.Length -> Some argv.[i + 1], Array.append argv.[.. i - 1] argv.[i + 2 ..]
            | _ -> None, argv
        let argv =
            match Array.tryFindIndex ((=) "--features-out") argv with
            | Some i when i + 1 < argv.Length ->
                Environment.SetEnvironmentVariable("SPIRAL_FEATURES_OUT", Path.GetFullPath argv.[i + 1])
                Array.append argv.[.. i - 1] argv.[i + 2 ..]
            | _ -> argv
        let argv =
            match Array.tryFindIndex ((=) "--types-out") argv with
            | Some i when i + 1 < argv.Length ->
                Environment.SetEnvironmentVariable("SPIRAL_TYPES_OUT", Path.GetFullPath argv.[i + 1])
                Array.append argv.[.. i - 1] argv.[i + 2 ..]
            | _ -> argv
        configureHopacFromEnvironment ()
        if isNull (Environment.GetEnvironmentVariable "SPIRAL_HOVERS") then Environment.SetEnvironmentVariable("SPIRAL_HOVERS", "0")
        let defaultTypeFlagsError = match defaultTypeFlagsResult with Error message -> Some message | Ok _ -> None
        if defaultTypeFlagsError.IsSome then
            eprintfn "%s" defaultTypeFlagsError.Value
            2
        elif argv.Length = 1 && argv.[0] = "--capabilities" then
            printfn "server-tcp test-blocks source-blocks resolve-manifest tokens"
            0
        elif argv.Length = 1 && argv.[0] = "--version" then
            let identityPath = Path.Combine(AppContext.BaseDirectory, "build-identity.json")
            let field (doc : System.Text.Json.JsonDocument) (name : string) =
                match doc.RootElement.TryGetProperty name with
                | true, value when value.ValueKind = System.Text.Json.JsonValueKind.String -> Some (value.GetString())
                | _ -> None
            if File.Exists identityPath then
                use doc = System.Text.Json.JsonDocument.Parse(File.ReadAllText identityPath)
                let version = field doc "version" |> Option.defaultValue "0.0.0-unstamped"
                let hash8 = field doc "content8" |> Option.orElse (field doc "sourceSha16" |> Option.map (fun s -> s.Substring(0, 8).ToLowerInvariant())) |> Option.defaultValue "unknown"
                let date = field doc "builtUtc" |> Option.map (fun s -> s.Substring(0, min 10 s.Length)) |> Option.defaultValue "unknown"
                printfn "spiral-compiler %s (%s %s)" version hash8 date
            else printfn "spiral-compiler 0.0.0-unstamped (no build-identity.json beside %s)" AppContext.BaseDirectory
            0
        elif (argv.Length = 2 || (argv.Length = 4 && argv.[2] = "--stall-seconds")) && argv.[0] = "--server-tcp" then
            let parsed, stallSeconds = if argv.Length = 4 then Int32.TryParse argv.[3] else true, 0
            if not parsed || stallSeconds < 0 then
                eprintfn "--stall-seconds must be a non-negative 32-bit integer"
                2
            else runTcpServer argv.[1] stallSeconds
        elif argv.Length = 3 && argv.[0] = "--server" then
            runServer argv.[1] argv.[2]
        elif argv.Length = 3 && argv.[0] = "--test-blocks" then
            runTestBlocks argv.[1] argv.[2]
        elif argv.Length = 3 && argv.[0] = "--binding-table" && Directory.Exists argv.[1] then
            let dir = Path.GetFullPath argv.[1]
            let manifest = [ "package.spiproj"; "spiral.toml" ] |> List.map (fun name -> Path.Combine (dir, name)) |> List.tryFind File.Exists
            match manifest with
            | None ->
                eprintfn "binding-table: %s has no package.spiproj or spiral.toml" dir
                2
            | Some manifest ->
                let readPackage (pdir : string) (pmanifest : string) =
                    let raw = File.ReadAllText pmanifest
                    let resolved = match withDerivedModules pdir raw with Ok text -> text | Error _ -> raw
                    let lines = (if isTomlManifest resolved then tomlManifestText resolved else resolved).Replace("\r\n", "\n").Split '\n'
                    let section (key : string) =
                        match lines |> Array.tryFindIndex (fun line -> line.TrimStart().StartsWith key) with
                        | None -> []
                        | Some at ->
                            lines.[at + 1 ..]
                            |> Array.takeWhile (fun line -> line.Trim () = "" || line.Trim () = "'''" || line.StartsWith " " || not (line.Contains ":" || line.Contains "="))
                            |> Array.filter (fun line -> line.Trim () <> "" && line.Trim () <> "'''")
                            |> Array.map (fun line -> line.Length - line.TrimStart().Length, line.Trim ())
                            |> List.ofArray
                    let modules =
                        section "modules"
                        |> List.fold (fun (parents : (int * string) list, acc) (indent, name) ->
                            let parents = parents |> List.filter (fun (depth, _) -> depth < indent)
                            let prefix = parents |> List.rev |> List.map snd |> String.concat ""
                            if name.EndsWith "/" then (indent, name) :: parents, acc
                            else parents, (prefix, name) :: acc) ([], [])
                        |> snd
                        |> List.rev
                    let isSpir (_, name : string) = name.TrimEnd('-').EndsWith "*"
                    let files =
                        modules
                        |> List.filter (isSpir >> not)
                        |> List.map (fun (prefix, name) -> Path.Combine (pdir, prefix + name.TrimEnd '-' + ".spi"), (name.EndsWith "-", prefix = ""))
                        |> List.filter (fst >> File.Exists)
                        |> List.map (fun (path, (isInclude, topLevel)) ->
                            let text = File.ReadAllText path
                            let edition = FormatterCli.editionOf path
                            edition, ({ Path = SpiralFileSystem.normalize_path path; Unit = (FormatterLexed.lexText path edition text).FileUnit; Text = text; Include = isInclude; TopLevel = topLevel } : BindingTable.PackageModule))
                    let packageRoot =
                        lines
                        |> Array.tryFind (fun line -> line.TrimStart().StartsWith "packageDir:")
                        |> Option.map (fun line -> Path.GetFullPath (Path.Combine (pdir, line.Substring(line.IndexOf ':' + 1).Trim ())))
                        |> Option.defaultValue pdir
                    let compilerPackages = Environment.GetEnvironmentVariable "SPIRAL_COMPILER_PACKAGE_DIR"
                    let deps =
                        section "packages"
                        |> List.map snd
                        |> List.choose (fun name ->
                            let bare = name.TrimEnd '-'
                            if bare.StartsWith "|" then
                                if String.IsNullOrEmpty compilerPackages then None else Some (Path.Combine (compilerPackages, bare.Substring 1), name.EndsWith "-")
                            else Some (Path.Combine (packageRoot, bare), name.EndsWith "-"))
                    modules, files, deps, modules |> List.filter isSpir |> List.length
                let modules, files, deps, spir = readPackage dir manifest
                let edition = match files with (e, _) :: _ -> e | [] -> FormatterCli.editionOf manifest
                let includes = files |> List.filter (fun (_, f) -> f.Include) |> List.length
                let depIncluded, depImports, depLoaded =
                    deps
                    |> List.fold (fun (included : Map<string, BindingTable.Bound> list, imports : Map<string, Map<string, BindingTable.Bound>>, loaded) (ddir, isInclude) ->
                        let dmanifest = spiproj_suffix ddir
                        if isInclude && File.Exists dmanifest then
                            let _, dfiles, _, _ = readPackage ddir dmanifest
                            let inc, imp = BindingTable.packageScope edition (dfiles |> List.map snd)
                            included @ inc, Map.fold (fun (m : Map<string, Map<string, BindingTable.Bound>>) k v -> m.Add (k, v)) imports imp, loaded + 1
                        else included, imports, loaded) ([], Map.empty, 0)
                let results = BindingTable.rowsOfPackageSeeded depIncluded depImports edition (files |> List.map snd)
                let body = results |> List.collect (fun (p, rows) -> BindingTable.tsv p rows |> List.tail)
                let header = BindingTable.tsv "" [] |> List.head
                let all = "binding_row v1" :: header :: body
                if argv.[2] = "-" then all |> List.iter (printfn "%s") else File.WriteAllLines(argv.[2], all)
                eprintfn "binding-table ok package=%s modules=%d files=%d includes=%d spir_skipped=%d packages=%d packages_loaded=%d rows=%d" (SpiralFileSystem.normalize_path dir) modules.Length files.Length includes spir deps.Length depLoaded body.Length
                0
        elif argv.Length = 3 && argv.[0] = "--binding-table" then
            let path = Path.GetFullPath argv.[1]
            if not (File.Exists path) then
                eprintfn "binding-table: no such file %s" path
                2
            else
                let text = File.ReadAllText path
                let edition = FormatterCli.editionOf path
                let unit = (FormatterLexed.lexText path edition text).FileUnit
                let shown = SpiralFileSystem.normalize_path path
                let lines = "binding_row v1" :: BindingTable.tsv shown (BindingTable.rowsOf edition unit shown text)
                if argv.[2] = "-" then lines |> List.iter (printfn "%s") else File.WriteAllLines(argv.[2], lines)
                eprintfn "binding-table ok file=%s rows=%d" shown (lines.Length - 2)
                0
        elif (argv.Length = 2 || argv.Length = 3) && argv.[0] = "--cell-placement" then
            let path = Path.GetFullPath argv.[1]
            let limit = if argv.Length = 3 then (match Int32.TryParse argv.[2] with | true, n when n >= 0 -> n | _ -> 10) else 10
            if not (File.Exists path) then
                eprintfn "cell-placement: no such file %s" path
                2
            else
                let text = File.ReadAllText path
                let edition = FormatterCli.editionOf path
                let unit = (FormatterLexed.lexText path edition text).FileUnit
                let shown = SpiralFileSystem.normalize_path path
                let declared = ExpectedFails.cellsOf path |> List.map (fun c -> c.first) |> Set.ofList
                let lines = text.Replace("\r\n", "\n").Split '\n'
                let failing line = declared.Contains line || lines.[line - 1].Contains " fails \""
                let far = BindingTable.cellPlacements shown text (BindingTable.rowsOf edition unit shown text) |> List.filter (fun c -> c.Between > limit && not (failing c.CellLine))
                for c in far do
                    printfn "%s:%i: WTY-CellPlacement: test %s sits %i top-level definitions after the latest one it uses (line %i); move it next to that definition" shown c.CellLine c.Cell c.Between c.DefinedAt
                eprintfn "cell-placement %s file=%s limit=%i far=%i" (if far.IsEmpty then "ok" else "found") shown limit far.Length
                if far.IsEmpty then 0 else 1
        elif argv.Length = 2 && argv.[0] = "--duplicate-definitions" then
            let path = Path.GetFullPath argv.[1]
            if not (File.Exists path) then
                eprintfn "duplicate-definitions: no such file %s" path
                2
            else
                let text = File.ReadAllText path
                let edition = FormatterCli.editionOf path
                let unit = (FormatterLexed.lexText path edition text).FileUnit
                let shown = SpiralFileSystem.normalize_path path
                let found = BindingTable.duplicateDefinitions text (BindingTable.rowsOf edition unit shown text)
                for d in found do
                    printfn "%s:%i: WTY-DuplicateDefinition: %s %s repeats line %i word for word; delete one of them" shown d.Second d.Kind d.Name d.First
                eprintfn "duplicate-definitions %s file=%s found=%i" (if found.IsEmpty then "ok" else "found") shown found.Length
                if found.IsEmpty then 0 else 1
        elif argv.Length = 2 && argv.[0] = "--resolve-manifest" then
            let dir = Path.GetFullPath argv.[1]
            let manifest = spiproj_suffix dir
            if not (File.Exists manifest) then
                eprintfn "resolve-manifest: no spiral.toml or package.spiproj in %s" dir
                2
            else
                match withDerivedModules dir (File.ReadAllText manifest) with
                | Error message ->
                    eprintfn "resolve-manifest: %s" message
                    1
                | Ok resolved ->
                    printf "%s" (if isTomlManifest resolved then tomlManifestText resolved else resolved)
                    0
        elif argv.Length >= 3 && argv.[0] = "--source-blocks" then
            runSourceBlocks argv.[1] argv.[2..]
        elif argv.Length >= 2 && argv.[0] = "--check-repeat" then
            let input = argv.[argv.Length - 1]
            let edits = argv.[1 .. argv.Length - 2]
            exit (runAttestationBounded "check-repeat" 3600000 (fun () ->
                let watch = Diagnostics.Stopwatch.StartNew()
                let first = runCheck ModulesOnly input
                eprintfn "check-repeat cold ms=%d exit=%d" watch.ElapsedMilliseconds first
                watch.Restart()
                let second = runCheck ModulesOnly input
                eprintfn "check-repeat warm ms=%d exit=%d" watch.ElapsedMilliseconds second
                for edited in edits do
                    File.AppendAllText(edited, (match Environment.GetEnvironmentVariable "CHECK_REPEAT_TEXT" with null | "" -> "\n" | t -> t.Replace("\\n", "\n")))
                    watch.Restart()
                    applyCheckEdit edited
                    let after = runCheck ModulesOnly input
                    eprintfn "check-repeat after-edit %s ms=%d exit=%d" (Path.GetFileName edited) watch.ElapsedMilliseconds after
                max first second))
        elif argv.Length >= 2 && argv.[0] = "--check" then
            match checkOptions (List.ofArray argv.[1 .. argv.Length - 2]) with
            | None ->
                eprintfn "usage: --check [--cells] [--peval rust,gleam,...] [--timeout-ms N] <entry.spi>, N a positive 32-bit integer"
                2
            | Some (scope, timeoutMs, peval) ->
                match lowMemoryCheck () with
                | Some code -> exit code
                | None ->
                    watchCheckParent ()
                    exit (runAttestationBounded "check" timeoutMs (fun () ->
                        let pevalRc = if peval.IsEmpty then 0 else runPevalCells peval argv.[argv.Length - 1]
                        let rc = runCheck scope argv.[argv.Length - 1]
                        if rc <> 0 then rc else pevalRc))
        elif (argv.Length = 3 || (argv.Length = 5 && argv.[1] = "--timeout-ms")) && argv.[0] = "--plan-ir" then
            let inputIndex = if argv.Length = 5 then 3 else 1
            let outputIndex = if argv.Length = 5 then 4 else 2
            let parsed, timeoutMs = if argv.Length = 5 then Int32.TryParse argv.[2] else true, 600000
            if not parsed || timeoutMs <= 0 then
                eprintfn "--timeout-ms must be a positive 32-bit integer"
                2
            else
                exit (runAttestationBounded "plan-ir" timeoutMs (fun () -> runPlanIr argv.[inputIndex] argv.[outputIndex]))
        elif (argv.Length = 3 || argv.Length = 5) && argv.[0] = "--batch" then
            let timeoutMs = if argv.Length = 5 && argv.[3] = "--timeout-ms" then int argv.[4] else 120000
            exit (runBatch argv.[1] argv.[2] timeoutMs)
        elif argv.Length >= 1 && argv.[0] = "format" then
            Spiral.spiral_compiler.FormatterCli.run (List.ofArray argv.[1..])
        elif argv.Length >= 1 && argv.[0] = "tokens" then
            Spiral.spiral_compiler.TokensCli.run (List.ofArray argv.[1..])
        elif argv.Length >= 1 && argv.[0] = "blocks" then
            Spiral.spiral_compiler.BlocksCli.run (List.ofArray argv.[1..])
        elif argv.Length >= 1 && argv.[0] = "feature-parity" then
            let cases (t : Type) = Microsoft.FSharp.Reflection.FSharpType.GetUnionCases t |> Array.map (fun c -> Microsoft.FSharp.Reflection.FSharpValue.MakeUnion (c, [||]))
            let names = [ "Gleam"; "Lua"; "Fsharp"; "Rust"; "Pascal"; "Zig"; "Wasm"; "Wgsl"; "Calyx"; "Kotlin"; "Swift"; "OpenQasm"; "Ebpf"; "Lean"; "Bend"; "TypeScript"; "C"; "Python + Cuda"; "Cpp + Cuda" ]
            let nameOf (backend : Spiral.spiral_compiler.Backend) =
                match names |> List.tryFind (fun name -> Spiral.spiral_compiler.Backend.parse name = Some backend) with
                | Some name -> name
                | None -> sprintf "%A" backend
            printfn "feature\tbackend\tsupport"
            for feature in cases typeof<Spiral.spiral_compiler.FeatureParity.Feature> |> Array.map unbox<Spiral.spiral_compiler.FeatureParity.Feature> do
                for backend in cases typeof<Spiral.spiral_compiler.Backend> |> Array.map unbox<Spiral.spiral_compiler.Backend> do
                    printfn "%s\t%s\t%A" (Spiral.spiral_compiler.FeatureParity.featureName feature) (nameOf backend) (Spiral.spiral_compiler.FeatureParity.support feature backend)
            0
        elif argv.Length >= 1 && argv.[0] = "dedup" then
            runDedup (List.ofArray argv.[1..])
        elif argv.Length >= 1 && argv.[0] = "split-units" then
            Spiral.spiral_compiler.SplitUnitsCli.run (List.ofArray argv.[1..])
        elif argv.Length >= 1 && argv.[0] = "format-corpus" then
            Spiral.spiral_compiler.FormatterCli.corpus (List.ofArray argv.[1..])
        elif argv.Length >= 1 && (argv.[0] = "build-file" || argv.[0] = "--build-file" || argv.[0] = "fsharp") then
            match parseBuildFileArgs argv with
            | Ok (jobs, timeoutMs, exitOnError) -> runBuildFiles jobs timeoutMs exitOnError
            | Error message ->
                eprintfn "%s" message
                2
        elif argv.Length = 2 || (argv.Length = 4 && argv.[0] = "--backend") then
            let backend, input, output =
                if argv.Length = 4 then argv.[1], argv.[2], argv.[3]
                else backendOfOutput argv.[1], argv.[0], argv.[1]
            let backend = match backend with "Cpp" -> "Cpp + Cuda" | "Python" -> "Python + Cuda" | b -> b
            source_lean <- Environment.GetEnvironmentVariable "SPIRAL_SOURCE_LEAN" <> "0"
            match applyPackageDefaults input with
            | Error message -> eprintfn "%s" message; exit 2
            | Ok () -> ()
            let server = new_server<Job<unit>, obj, string option, Job<unit>, unit> ()
            let router = DiagnosticRouter()
            let revisions = SourceRevisionStore()
            let cache = CompilationCache(false)
            startDiagnosticPump server.errors router
            let compileResult =
                if spiral_compiler.Backend.parse backend = Some spiral_compiler.FsharpBackend && String.Equals(Environment.GetEnvironmentVariable "SPIRAL_DIRECT_PROJECT_BUILD", "1", StringComparison.Ordinal) then
                    directProjectCompileFsharp input output
                else
                    let result = ref (Error "compile thread did not finish")
                    let worker = Threading.Thread((fun () -> result.Value <- compileTestEntry server.supervisor router revisions cache server.job_val backend input output cliTestEntry), 1 <<< 30)
                    worker.Start()
                    worker.Join()
                    result.Value
            match compileResult with
            | Ok (bytes, binding, revisionMode) ->
                printfn "compiled %s -> %s (%s, %d bytes, entry=%s, revision=%s, pid=%d)" input output backend bytes binding revisionMode Environment.ProcessId
                0
            | Error message ->
                eprintfn "%s" message
                5
        else
            eprintfn "usage: SpiralCompiler [--default-int i8|i16|i32|i64|u8|u16|u32|u64] [--default-float f32|f64] [--backend Fsharp|C|Rust|Pascal|Zig|Wasm|Wgsl|Calyx|Kotlin|Swift|OpenQasm|Ebpf|Lean|Bend|TypeScript|Lua|Gleam|\"Cpp + Cuda\"|\"Python + Cuda\"] <input.spi> <output.fsx|.c|.rs|.pas|.zig|.wat|.wgsl|.futil|.kt|.swift|.qasm|.ebpf|.lean|.bend|.ts|.lua|.gleam|.cpp|.py> | --check INPUT.spi | --test-blocks INPUT.spi OUTPUT.tsv|- | --source-blocks OUTPUT.tsv|- INPUT.spi [INPUT.spi ...] | --capabilities | --plan-ir [--timeout-ms N] INPUT.spi OUTPUT.ir | --batch JOBS.tsv RESULTS.tsv [--timeout-ms N] | --server SOCKET INPUT.spi | --server-tcp SOCKET [--stall-seconds N] | build-file IN OUT [IN OUT ...] [--timeout MS] [--exit-on-error] | fsharp IN.spi [--timeout MS] | format FILE|DIR ... [--check] [--no-split-literals] | format --stdin --path PATH | format-corpus check|space|convert|flatten|format [--list FILE] [--out DIR] CORPUS.tsv"
            2

    [<EntryPoint>]
    let main rawArgv =
        match reexecWithGen0Budget rawArgv with
        | Some code -> code
        | None -> mainBody rawArgv
