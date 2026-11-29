open System
open System.IO
open Spiral.spiral_compiler

let root = Path.GetFullPath(Environment.GetEnvironmentVariable "ORACLE_ROOT")
let out = Environment.GetEnvironmentVariable "ORACLE_OUT"
let listIn = Environment.GetEnvironmentVariable "ORACLE_LIST_IN"

let rolling (text : string) =
    let bytes = Text.Encoding.UTF8.GetBytes text
    let mutable h = 0L
    for b in bytes do h <- (h * 1000003L + int64 b + 1L) % 2147483647L
    $"{h}|{bytes.Length}"
let digest (r : Result<string, string>) =
    match r with
    | Ok text -> rolling text

    | Error message -> "error:" + message

let keyOf (line : string) =
    let t = line.Trim ()
    let e = t.IndexOf '='
    if e > 0 && not (t.StartsWith "#") then t.Substring(0, e).Trim () else ""

let marker = "\nmodules = '''\n"
let blockOf (text : string) =
    let start = text.LastIndexOf marker
    let body = text.Substring (start + marker.Length)
    body.Substring (0, body.Length - "\n'''\n".Length)

let rows =
    File.ReadAllLines listIn
    |> Array.filter (fun x -> x <> "")
    |> Array.toList
    |> List.collect (fun rel ->
        let manifest = Path.Combine (root, rel)
        let dir = Path.GetDirectoryName manifest
        let source = File.ReadAllText manifest
        let plain = $"{rel}\tplain\t{digest (derivedModulesBlock dir [])}"
        let derived = isTomlManifest source && not (source.Replace("\r\n", "\n").Split '\n' |> Array.exists (fun line -> keyOf line = "modules"))
        if derived then [ plain; $"{rel}\tderived\t{digest (withDerivedModules dir source |> Result.map blockOf)}" ] else [ plain ])
File.WriteAllLines(out, rows)
printfn "oracle block rows %d derived %d" rows.Length (rows |> List.filter (fun r -> r.Contains "\tderived\t") |> List.length)
