open System
open System.IO
open Spiral.spiral_compiler

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"

let text (s : RString option) = match s with Some (_, x) -> x | None -> "-"

let caseName (x : obj) =
    if isNull x then "null"
    else
        let t = x.GetType()
        let flags = Reflection.BindingFlags.Public ||| Reflection.BindingFlags.NonPublic
        if Microsoft.FSharp.Reflection.FSharpType.IsUnion(t, flags) then
            let case, _ = Microsoft.FSharp.Reflection.FSharpValue.GetUnionFields(x, t, flags)
            case.Name
        else t.Name

let rec modules (prefix : string) (xs : RawFileHierarchy list) =
    xs |> List.collect (function
        | RawFileHierarchy.Directory (_, (_, name), children) -> modules (prefix + name + "/") children
        | RawFileHierarchy.File (_, (_, name), topDown, isInclude) -> [ $"{prefix}{name}|top_down={topDown}|include={isInclude}" ])

let packageRow (p : RawSchemaPackages) = $"{p.name}|compiler_dir={p.is_in_compiler_dir}|include={p.is_include}"

let rowsOf (rel : string) (manifest : string) =
    let row field value = $"{rel}\t{field}\t{value}"
    let source = System.IO.File.ReadAllText manifest
    let format = if isTomlManifest source then "toml" else "spiproj"
    let pdir = Path.GetDirectoryName manifest
    let parsed =
        match withDerivedModules pdir source with
        | Ok text -> config text
        | Error message -> Error [ (Unchecked.defaultof<VSCRange>, message) ]
    [ yield row "format" format
      match parsed with
      | Ok s ->
          yield row "status" "ok"
          yield row "name" (text s.name)
          yield row "version" (text s.version)
          yield row "moduleDir" (text s.moduleDir)
          yield row "packageDir" (text s.packageDir)
          yield row "defaultInt" (text s.defaultInt)
          yield row "defaultFloat" (text s.defaultFloat)
          yield row "edition" (text s.edition)
          yield row "dialect" (text s.dialect)
          yield row "autoExport" (text s.autoExport)
          yield! modules "" s.modules |> List.mapi (fun i m -> row $"module.{i}" m)
          yield! s.packages |> List.mapi (fun i p -> row $"package.{i}" (packageRow p))
          yield! s.link |> List.mapi (fun i p -> row $"link.{i}" (packageRow p))
      | Error errors ->
          yield row "status" "error"
          yield! errors |> List.mapi (fun i (_, message) -> row $"error.{i}" (message.Replace('\n', ' ').Replace('\t', ' '))) ]

let skip (path : string) =
    let p = path.Replace('\\', '/')
    p.Contains "/node_modules/" || p.Contains "/.git/" || p.Contains "/bin/" || p.Contains "/obj/" || p.Contains "/target/"

let manifests =
    [ "spiral.toml"; "package.spiproj" ]
    |> List.collect (fun name -> System.IO.Directory.EnumerateFiles(root, name, SearchOption.AllDirectories) |> List.ofSeq)
    |> List.filter (skip >> not)
    |> List.sort

let rows =
    manifests |> List.collect (fun m -> rowsOf (Path.GetRelativePath(root, m).Replace('\\', '/')) m)

System.IO.File.WriteAllLines(out, rows)
let corpus =
    manifests
    |> List.map (fun m -> System.IO.File.ReadAllBytes m)
    |> Array.concat
    |> Security.Cryptography.SHA256.HashData
    |> Convert.ToHexString
printfn "oracle manifests %d rows %d corpus16 %s" manifests.Length rows.Length (corpus.Substring(0, 16).ToLowerInvariant())
