# Working on the Spiral compiler

Layout: `spiral_compiler.fs` is the core; `dotnet/` holds the .NET projects (`host`, `core`, `lib`, `runtime-compat`);
`scripts/` the build and test tooling; `tests/` the matrix and fixtures; `samples/` the sample folders until
SAMPLES-OUT-OF-TMP retires them; `hopacsota/` the parallel-core plan; the `.spi` modules beside the core (listed in `package.spiproj`) the self-hosted compiler in Spiral.
This directory is the bundle root (`$BundleRoot`, `SPIRAL_WORKSPACE_ROOT`); matrix rows are keyed by paths relative to it.

Rules for humans and LLM sessions (browser sandbox or local Windows) that change the compiler.

## One core, two builds

`apps/compiler/spiral_compiler.fs` is the only compiler core. (The gpt5parallel evaluator, a parallel Hopac core kept
in the same file as `#if SPIRAL_CORE_GPT5PARALLEL` section pairs, was retired on 2026-10-31 by the user's decision;
its history is in the GPT5PARALLEL-RETIRE backlog item.)

| | single-flight | hopacsota |
|---|---|---|
| What it is | the sequential evaluator, every backend | single-flight plus the parallel evaluation layer (`SPIRAL_CORE_HOPACSOTA`) |
| Role in tests | **oracle**: its results are `<cache>/baseline/EXPECTED.tsv` (`-Accept`) | **candidate**: scored by how much of the oracle it reproduces |
| Plan | backend work: "Advancing the single-flight lane" below | phases, checks and scoreboard: `hopacsota/PLAN.md` |

Switching is only a build/test argument: `-Mode single-flight` or `-Mode hopacsota`. `-Mode hopacsota` (2026-10-15)
builds single-flight plus the hopacsota layer (`SPIRAL_CORE_HOPACSOTA`; plan in `hopacsota/PLAN.md`): `build.ps1`
runs `scripts/hopacsota-lint.ps1` (checks G1 size and G2 banned constructs) first, the matrix treats it as the
candidate (its unreproduced rows are `missing`), and `projection-hash.ps1 -Seams` checks that single-flight changed only
by `PartEvalSeams` calls. Since 2026-10-16 (pack-1v) the layer is the `PartEvalSeams` pair before PartEval:
single-flight's side is inline no-ops, so its output is unchanged, and hopacsota's side defers type-known bodies
(closures, annotated methods) to a single-threaded worklist chosen by `SPIRAL_HOPACSOTA_POLICY`
(`inline` by default, `dfs`, `bfs`, `random:<seed>`), keeps globals and compile-time prints in per-key lists merged in
single-flight's depth-first order, and raises the error single-flight would have raised first. `-Seams` takes
`-BaseFile <source>` and ignores whitespace, so a body moved into a seam closure counts only its seam line. Phase 1 check
numbers are in `hopacsota/PLAN.md`. Both binaries
live side by side in the cache, so the same fixture can be compared across modes in seconds.

## The loop

**Iterate on a candidate copy of the core**: `build.ps1 -Configuration Debug -CoreSource <copy>` builds a
Debug compiler from an edited copy without touching `spiral_compiler.fs` or the Release binaries other lanes
use; trial it with `SPIRAL_COMPILER_DLL` pointing at that Debug build. Build the Release monolith for timings
and the final suite runs.

```powershell
pwsh scripts/build.ps1 -Configuration Debug -CoreSource <copy.fs>   # candidate build (add -Mode hopacsota for the layer)
pwsh scripts/trial.ps1 <sample>                                     # trial/test/apps runs use SPIRAL_COMPILER_DLL while it is set
pwsh scripts/build.ps1                                              # the Release monolith: timings, final suites
pwsh scripts/test.ps1 -Suite frontier                               # seconds per fixture, low timeouts
pwsh scripts/test.ps1 -Suite frontier,smoke                         # widen once the frontier is green
pwsh scripts/test.ps1 -Mode hopacsota -Suite all                    # the candidate against the oracle
```

For the edit loop, `pwsh scripts/test.ps1 -Suite fast -Native` runs the rows that changed most per second of their
cost. `scripts/fast-tier.ps1` mines this mode's `<cache>/runs/*/results.tsv`
(older `examples/` ids fold into `samples/`; runs with more than 20% timeouts are skipped) and writes
`<run dir>/fast-tier.tsv`, with nothing stored in the tree. The selection fills a budget from `tests/matrix.psd1` `Fast`
(600 s of summed median row cost) in four passes: the cheapest row of every backend and sample family, every row with
fewer than 5 runs, the cheapest row of every distinct outcome-flip history
(the runs in which a row's compile or native outcome changed), then by signal per second. Signal is residual changes
plus twice the outcome flips, and a row that only repeats a covered flip history with no residual change is skipped. The
flip-history pass exists because 992 rows ever flipped but share only 157 histories: most flips are whole backend lanes
changing in the same run. A non-C row brings its C oracle row with it. Rows missing from the latest full run always run,
outside the budget. On 2026-10-14 that was 222 new Bend rows, so a fast run had about 893 jobs until a full run recorded
them. `-Accept` and `-Record` refuse it. A fast run leaves `fast-tier.tsv` in its run directory, and such runs never add
signal (they still update the last-seen state and costs), so the rows the tier picks do not score higher for being
picked. Measured 2026-10-14 over 916 single-flight runs: 671 of 3,872 rows, 10.2% of the summed cost, all 130 flip
histories of the current rows, 49.3% of the raw signal. At 1,200 s it is 1,237 rows and 78.1%; at 300 s, 316 rows, 129
of 130 histories and 19.8%. Without the flip-history pass, 600 s reached 55.9% of the raw signal but only 85 of the 130
histories, because the raw sum counts co-flip twins. The mining is a left fold over the runs in time order. Its state is
cached in `<cache>/fast-tier-fold/` with a stamp per run
(name, `results.tsv` size and mtime, the `fast-tier.tsv` marker), and later calls mine only the runs added since. If any
earlier stamp changed, the whole history is recomputed. Measured 2026-10-17 over 995 runs: 54 s before, 10 s after, and
the selection list is byte-identical to a full recompute after a run is appended. Signal means a row changed during
development. That is a proxy: it does not prove the row catches bugs, so accept only from `-Suite all`.

`-ReuseCompile` (2026-10-17) does for compiles what `-ReuseNative` does for native runs. Every run stores each
`ok`/`error` compile in `<cache>/compile-memo/<key>.json`, with the output bytes beside it for an `ok` row. The key
covers the sha256 of every DLL in the compiler's folder, every `.spi`/`.spir`/`.spiproj` under the bundle, `lib/` and
the core package dir (271 samples reach packages through `packageDir: ../..`, so the whole source tree counts), every
`SPIRAL_*` variable except the cache dir, native and Cells ones, the mode, and the job's backend, input, output and
timeout. A replayed `ok` row writes its stored output back when the file differs, and its detail ends in
`compile-reused`. Timeouts, crashes and `emitted` rows are never stored, and `-Accept`/`-Record` refuse the flag.
Measured: an unchanged compiler and tree replay all 6,915 compiles in 2.3 s (226 s cold), and with `-ReuseNative` the
whole `-Suite all -Native` run takes 73 s with 0 cells different. A `SPIRAL_*` change
(`SPIRAL_IF_NESTING_LIMIT` set to its default) replays nothing. Each run deletes compile-memo entries unused for 2 days
and native-memo entries unused for 14 days, and a replay refreshes its entry's timestamp. Compile entries are tied to
one compiler build (176 MB after one day of builds), while native entries outlive compiler changes (1 MB for 11k).

Release builds are byte-reproducible across cache folders (2026-10-17). Three things make that hold:
- `build.ps1` stages the core under the shared cache as `core-src/<mode>/<sha16>/spiral_compiler.fs` and passes
  `-p:PathMap=<cache>=<shared cache>`.
- `Directory.Build.props` writes the SDK's `AssemblyAttributes.fs` to `<shared cache>/obj-shared/<project>/`, because
  F#'s compressed signature data embeds the path of every compiled source and `--pathmap` doesn't rewrite it.
- `Resolve-SpiralDotnet` uses the shared cache's SDK for a private `SPIRAL_BIN_CACHE_DIR`. Before, it fell back to
  whatever `dotnet` was on PATH.

A candidate built in a private cache from the same source therefore has the same
`SpiralCompiler.dll`/`SpiralCompilerCore.dll` sha256 as the installed build, which proves an apply or install by hash. A
same-folder rebuild was already deterministic. `build.ps1` builds with the newest installed SDK whose bundled runtime
the system `dotnet` also has: a temporary `global.json` in `<cache>/build-cwd/<sdk>/`, with crossgen2 targeting that
runtime. That way the binaries' `runtimeconfig.json` never requires a runtime that consumers launching them through the
system `dotnet` lack. On 2026-10-17 an rc.2 build demanded the 11.0.0-rc.2 runtime and broke rig's regeneration, which
runs the compiler through `C:\Program Files\dotnet` (rc.1 only). ReadyToRun images are shared across cache folders
(2026-10-22): `Invoke-SpiralReadyToRun` keys each image by the sha256 of the IL dll, the runtime and target, and the IL
hashes of the dlls it references (read from its metadata, all hashed before any dll in the folder is replaced), and
keeps it in `<shared cache>/r2r-cache/`. A fresh candidate cache then copies the 21 unchanged third-party images instead
of running crossgen2 on each; on 2026-10-22 under load those runs took over 30 min of one review. crossgen2 is
deterministic, so a reused image has the bytes a fresh run would write, and install-by-hash still holds. Entries unused
for 30 days are deleted.

Every `-Native` run stores each row's native outcome in `<cache>/native-memo/<key>.json`, keyed by the output's bytes,
the backend, the row's C flags and `c-shim.h`, and a signature of `test.ps1`'s native code
(`Build-And-Run`, `Invoke-Native`, `Get-CFlags` and the native tier block, found through the script's AST, so other
matrix edits keep the memo), every native tool (resolved through scoop shims and `current` junctions to the versioned
file, with size and mtime), `SPIRAL_CXX` and `tests/native-shims`. Since 2026-10-19 that signature is per backend: a
row's key holds its own backend's `if ($job.Backend -eq ...)` block or `switch` clause in `Build-And-Run`, the rest of
`Build-And-Run` with every backend block cut out, the other native functions and the native tier block, and only the
tool stamps that code references, so editing the Rust clause or bumping the WGSL runner reruns only Rust or Wgsl rows
(pack 5 changed both and reran all 6,508 native rows; with per-backend keys about 490). A backend without its own block
uses the key of all blocks. `-ReuseNative` replays stored outcomes (their `detail` ends in `native-reused`) and runs
only rows whose key is new. A native outcome depends only on those inputs, so a compiler change that leaves a residual
unchanged cannot change that row's native result. Timeouts and build failures without a message are never stored.
`-Accept` and `-Record` refuse it, so the accept run still runs every row and must reproduce a `-ReuseNative` review.
Measured 2026-10-17: the native tier went from 1,298 s to 9.3 s (5,892 rows replayed, 0 of 6,906 rows different from the
baseline), and changing `SPIRAL_CXX` replays nothing.

Every `-Native` run writes `<run>/toolchain.tsv`, one row per native tool with `Get-ToolStamp`'s identity
(scoop shims and `current` junctions resolved to the versioned file, plus size and mtime). `-Accept` stores it as
`<cache>/baseline/toolchain.tsv`. Later runs print the tools whose stamp differs from it, and `-Accept` refuses such a
run unless `-AcceptToolchain` is given. On 2026-10-18 the user PATH listed scoop mingw 16.2 (UCRT) before gcc 15.2
(msvcrt), so two sessions resolved different C compilers: their reviews had identical residuals but 3 C exit cells
differed (SPIRAL-C-UCRT-HEAP, SPIRAL-C-UCRT-ABORT-EXIT). Pin `SPIRAL_CC` for reviews and accepts until the baseline
moves to UCRT.

For one fixture, skip the suite: `pwsh scripts/trial.ps1 <sample> [-Mode single-flight] [-Backend C]`
compiles `samples/<sample>` directly and prints exit code, time and the first result line per run.
- `-Repeat 5` exposes races: the outcomes line flags runs that differ.
- `-Stacks 12` takes a `dotnet-stack` dump if the compiler is still running after 12 s: hangs.
- `-Profile 40` records a 40 s sampled-thread profile and prints its hottest frames: slowness. For the
  evaluator's own thread,
  `pwsh scripts/profile-speedscope.ps1 <run.speedscope.json> -View Thread [-Threads n] [-Rows n]` prints
  inclusive time per frame on the busiest thread(s).

Logs go to `<cache>/trials/<sample>/`. Two DLLs on one sample:
`pwsh scripts/bench-pair.ps1 -A <dll> -B <dll> -Sample <name> [-Backend C] [-Rounds 5]` compiles in a fresh process
per run (no warm server, no compile memo) with the order alternating per round, and prints medians, B/A and each side's
output size; a B/A inside about 4% is noise under suite load. `-Native` (C only) also builds each output with the
matrix's C flags plus the sample's own `c-shim.h`, runs it and reports the median run time and exit codes per side, and
every pair appends a `bench` row to `<cache>/ledger/runs.tsv`. `-QuietCores <n>` samples the machine's busy cores for 2
s before each compile and also prints the medians over only the rounds where every sample stayed below `n`. On
2026-10-21 a 1.46x B/A on a shared box didn't reproduce in direct runs, because other lanes' builds dominated the
medians. The CI compiler job's results: `pwsh scripts/ci-runs.ps1 [-RunId N]` downloads its `compiler-oracle`
artifact into `<cache>/runs/ci-<id>`, where `compare-runs.ps1` can diff it against a local run.

`-Parallel` defaults to half the logical CPUs, capped at one worker per 1.5 GB of free memory; don't drop to 1
unless memory is short.

`-ChangedBetween <control results.tsv>,<candidate results.tsv>` (2026-11-03) keeps only the samples whose residual
differs between two runs, matched by id and backend, for the native half of a pack review: run both arms without
`-Native`, then rerun both arms with `-Native -ChangedBetween` on those two files. It exits 0 at once when nothing
changed. `-Accept` and `-Record` refuse it. `-BackendsFrom <before.fs>,<after.fs>` sets `-Backend` (when none is given)
to the backends whose codegen the change touches. Changed lines are aligned positionally, resyncing on 3 equal lines
within 400. Each one maps to its file's nearest `/// ## Codegen<X>` header, or `/// ### codegen<X>` inside a shared
section. A change anywhere else (PartEval, CodegenUtils, Infer) keeps every backend. Checked against this session's
packs: pack31 maps to Lua, pack28 and pack30 to Rust, pack29 to every backend (it changed PartEval's ExternCalls).

`-Suite linked` (2026-11-03) runs the multi-unit cases in `tests/matrix.psd1` `Linked`, each a `samples/linked_<name>/`
folder with one package per subfolder. The root unit is the one no other unit lists under `packages:`. It and the
transitive closure of `link:` are compiled in post-order into `<cache>/runs/<run>/linked/<case>/<backend>/`. Rust units
become rlibs, each given `--extern` for every unit built before it. Zig files sit side by side. Gleam units go into the
persistent `<cache>/scratch/<mode>/gleam-linked` project, with the root as `src/main.gleam` and run through
`spiral_run`. A case expects `Exit` (the root's exit code) or `Error` (text the compile must fail with). `Calls` names
exports the root must call through the unit, so a call that silently inlines fails the `linked` column. The suite runs
outside the worker pool and does not combine with other suites.

A unit whose manifest says `auto-export: monomorphic` exports, without export lines, every top-level definition of its
own modules that has an annotated single parameter group and no forall, as `<unit>_<name>`
(AUTO-EXPORT-1; `SPIRAL_AUTO_EXPORT_TRACE=1` prints the candidates). A curried definition whose groups are each one
annotated variable (`f (a : t) (b : u) : r`) also gets a synthesized `f__uncurried` over the tuple of its parameters,
exported as `<unit>_f__uncurried`, and a consumer call that applies all of its arguments (`f x y`) links to it as one
cross-unit call (AUTO-EXPORT-2; the trace prints each synthesis). A partial application, or a curried group with a
pattern other than an annotated variable, inlines. Polymorphic definitions are not exported this way. The candidates are
the definitions of every module in the unit's package, not just its entry file; when two modules define the same name,
the entry's own definition wins (AUTO-EXPORT-3). `auto-export: double,square` (names separated by
spaces, commas or tabs) applies the same rules to only the named definitions; an allowed `f` also allows its
`f__uncurried` (LINKED-AUTO-EXPORT-NAMED, sample `linked_rust_auto_export_named`). When you split a package into a unit, list the unit after the lib
packages under `packages:`: later packages shadow earlier ones, so a unit module named like a lib module (`wire`) would
otherwise lose to lib's. A direct call to a definition that its linked unit exports only through a lambda wrapper
inlines, and the consumer build prints a warning naming the export (LINKED-EXPORT-LAMBDA-WARN). A `Linked` case can
assert such a warning with `Warns = '<text>'`.

A record update may change a field's type arguments (a phantom or state index: `xsd particle 'a` to `xsd particle b`)
but not its type constructor: `{ r ?| x = "text" }` on an `i32` field is `ETY-RecordUpdateRetypesField`, and on a
nominal record any field-type change is a unification error (RECORD-UPDATE-TYPE-CHANGE).

`-Suite families` (2026-11-04) runs the Cells test-block families: every `*_family` module listed in
`tests/families/package.spiproj` (export_family is Cells-only and not listed). It sets `SPIRAL_COMPILER_DLL` to the
compiler under test and runs `scripts/test-blocks.ps1 -Compiler process` into the run dir, and it fails on any DISAGREE.
On pack34 it gives 150 rows, all agreeing. Like `linked`, it does not combine with other suites.

Compile statuses: `ok` (returned code), `emitted` (the core wrote the residual during the run but the
compile never returned), `error`, `timeout`,
`crash`. Baseline verdicts: `parity`, `emitted-parity`, `*-residual-differs`, `FIXED` (oracle had no
result, this run produced one), `no-oracle` (neither did), `missing` (hopacsota) / `REGRESSED` (single-flight)
when an expected result or an expected rejection is not reproduced, `UNEXPECTED-OUTPUT` (code for a
program the oracle rejects), `NATIVE-DIFF`. A hang or crash never matches an expected rejection.

Timeouts are deliberately small (frontier/examples/smoke 20 s, contracts 30 s, mega 180 s): once the
core library is warm, a small sample compiles in well under a second in single-flight, so anything slower
is a hang; a timeout never matches an expected rejection. Override with `-TimeoutSec` only for deliberate
profiling.

`scripts/test.ps1` sets `DOTNET_GCgen0size=0x10000000` (a 256 MB gen0 budget: deep evaluation stacks make every
gen0 collection costly); hopacsota's own knobs (`SPIRAL_HOPACSOTA_POLICY`, `_WORKERS`, `_SHARDS`, `_STATS`, `_TRACE`)
are in `hopacsota/PLAN.md`.

The core: `SPIRAL_REFERENCES_OUT=<file>` makes prepass append one row per top-level definition
(`def`, path, line, name; `inl`, recursive `inl`, nominal and union constructors at the nominal's line, prototypes) and
per use that resolves to one outside local scope or to a known definition through `open`
(`use`, path, line, name, then the definition's path, line and name; module heads are not uses, their members are) when
the process exits; `scripts/lib-usage-references.ps1` turns it into a per-definition census plus the most frequent
unresolved names. The matrix samples import samples/core rather than lib/spiral, so a census of lib usage needs the
consumer builds (Cells over lib, apps, rig, blog), not the sample suite. `SPIRAL_IF_NESTING_LIMIT=<n>` (default 1,000):
dynamic `if` branches nested on one evaluation
path before partial evaluation stops with `error[EJP0040]`, a rustc-style report of the runaway inline
recursion (span, repeating cycle, entry path, the join-point fix). `SPIRAL_UNION_NESTING_LIMIT=<n>` (default 256): union
types
nested inside one union layout before partial evaluation stops with `error[EJP0041]` (a type index that grows at every
level, as in a GADT whose case payload names the successor index; keep the recursion static or erase the index with an
existential).

`-WarmRecycle` serves a worker's jobs from one warm compiler process and recycles it after a failure: an error or
timeout in a process that already served a build is not recorded, the host exits 4 and the job runs again first in
a fresh process, whose verdict counts. `-FreshProcess` runs one process per job.

`SPIRAL_BATCH_RECYCLE_RSS_MB=<n>` (off by default) makes `--batch` recycle the same way once its working set passes
`n` MB after a job: it exits 4 and the remaining jobs run in a fresh process. A warm compiler's RSS creeps with every
compile (GC-committed free space plus a slow live creep, COMPILER-WARM-RSS-RETENTION), so long batches, fuzz workers
and suite workers set it. `scripts/memory-check.ps1` measures that growth automatically: it runs frontier samples
through one warm `--batch` process for several cycles, gcdumps the heap at each cycle boundary, and fails when the heap
or RSS slope per compile exceeds its limit (COMPILER-MEMORY-GROWTH-GATE). Measured 2026-11-22 on a Linux build node over 648
compiles: without recycling RSS grows 0.895 MB per compile to a 1522 MB peak; with `=900` it grows 0.166 MB per compile
(heap 0.003), peaks at 928 MB with 5 restarts, and costs 1.2% of compile time.

`scripts/fuzz.ps1` is the differential fuzz runner (COMPILER-DIFF-FUZZ-M2). It compiles the seed driver once (the
`fuzz_sweep` module of the self-hosted package, reading its seed range from `FUZZ_*` environment variables), then per round writes
`-RoundSeeds` generated programs of one size (cycling `-Sizes`), compiles every seed on every `-Backends` entry through
`-Workers` warm `--batch` processes with `SPIRAL_BATCH_RECYCLE_RSS_MB=-RecycleMb` (a recycled worker reruns its
remaining jobs), builds and runs each output with the matrix's own tools (`Get-SpiralNativeTools`), and compares
stdout and exit with the generator's own `expected.json`. Verdicts accumulate in `<OutDir>/verdicts.tsv`; every seed
with a disagreement, compile error or build failure is copied to `-ReproDir`; each round's folder is deleted, so disk
stays flat. It stops at `-Until` or after `-Rounds`. Call it in process with a hashtable (`& fuzz.ps1 @params`):
`pwsh -File` passes a comma list as one string. Measured 2026-11-23 on moon: 80 of 80 agree in the smoke run, then
800 of 800 in the first two overnight rounds (C and Rust, 4 workers, recycle at 1024 MB).

## Advancing the hopacsota build

`hopacsota/PLAN.md` holds the phases, checks and scoreboard. When a larger sample fails under a hopacsota
policy, cut the smallest reproduction into a new `samples/frontier_<name>` fixture (`packages: |core-` gives the
standard library) and fix that. Prefer fixing root causes over adding telemetry: a change that adds projections,
ledgers or HUD lanes without moving a fixture is not progress.

## Advancing the single-flight lane

Backend work happens in the core's own generators (`codegenRust`, `codegenPascal`, next to
`codegenFsharp`/`CodegenC` in `apps/compiler/spiral_compiler.fs`; no backend is translated from another's
output) and is proven by
`pwsh scripts/test.ps1 -Suite examples -Native`: C is the semantic oracle, Rust and Pascal must match its
exit code and stdout (`oracle` column). Add a fixture under `samples/<name>` for any new construct and
commit the outputs the compiler writes next to it. Changes to the single-flight core must keep `-Suite all -Native` free
of `REGRESSED`,
`NATIVE-DIFF` and `DISAGREE`, then refresh the oracle with `-Accept`. `-Oracle <backend>` (2026-10-16) computes the
`oracle` column against that backend's rows instead of C's: C's own rows are then compared too, and a sample without a
row of the oracle backend is `no-<backend>`. Measured on pack-1w's baseline, Zig rows cover 454 of the 493 samples that
have a native C row; the other 39 are C-only samples or samples written for one backend (`ebpf_*`, `rust_*`). A `Known`
entry in `tests/matrix.psd1` can name an `Oracle`, and then it applies only under that oracle; entries without one apply
under every oracle. Under `-Oracle Zig` (2026-10-17), the only sample that disagrees is `dynamic_array_bounds_negative`:
Zig, Lean, Bend and Gleam trap the out-of-bounds index with exit 3, C, Pascal, Wasm, Kotlin and Lua read 0 unchecked,
and Rust panics with exit 1. Its entries are therefore scoped to the C oracle for the checked backends and to the Zig
oracle for the unchecked ones. Under a non-C oracle, a sample without an oracle row is compared with its C row instead;
its detail starts with `oracle C (no <oracle> row)`, and only the C row itself stays `no-<oracle>`. 38 samples have no
Zig row by nature: C-ABI shims, C-only macros, and samples written for eBPF, Rust or Python. Adding all of them to the
Zig list on 2026-10-17 gave 15 compile errors and 23 C-only build failures. With the fallback, `-Oracle Zig` and
`-Oracle C` both agree on 5,388 rows with DISAGREE 0, so Zig is an equivalent oracle. Since 2026-10-17 `-Oracle` takes a
list; it defaulted to `C,Zig` until the 2026-10-19 flip to `Zig,C`: the first entry fills the `oracle` column as before,
and every row that agrees with it is also compared with each further oracle; a mismatch there is `DISAGREE`
(detail `vs <oracle> oracle: ...`) unless a `Known` entry scoped to that oracle covers it
(detail `known vs <oracle> oracle: ...`). The Zig rows run anyway, so the second oracle adds no native time; measured on
single-flight-20261017-190454: DISAGREE 0, and the 4 `dynamic_array_bounds_negative` rows of the unchecked backends are
the only Zig-scoped known ones.

`!!!!BackendSwitch` evaluates every arm, in key order, on every backend, in both cores. The current backend's arm
produces the value; every other arm is evaluated only for its type, which must equal the current arm's, so a mismatch is
a compile error on every backend (the cross-target check Kotlin Multiplatform does for `expect`/`actual`) and
compile-time state (hash maps the arms touch) is the same whichever backend is built. That validation is hermetic: it
pushes into a throwaway statement list and allocates variables from its own counter starting at 1 <<< 30
(`backend_switch_validation_tags`), so no tag it uses can reach the residual
(a `v1073741824` in an output would be a leak) and a backend's residual numbering does not depend on the other backends'
arms. Each (backend, arm closure) pair is validated once per build: single-flight keys `backend_switch_validated` by the
closure's `RData`, gpt5parallel keeps the same cache in a `ConcurrentDictionary` cleared with the join point
dictionaries. Before 2026-10-12 single-flight validated with the shared counter, so its numbering skipped the tags of
discarded arms, and gpt5parallel skipped validation (`backend_switch_validate_all` was off since 2026-10-02 for speed):
the cores emitted different text for every BackendSwitch sample (83 rows) and gpt5parallel did not type check other arms
at all. Proof: single-flight-20261012-021057, hopac-20261012-030055 and restore single-flight-20261012-041719
(3,768 rows each): the 83 rows whose emitted text differed across the cores now match
(cross-core residual differences 0, behaviour differences 0, gpt5parallel missing 0), the restore reproduces its rung
row for row; accepted 2026-10-12 05:07 with a reproduction run (0 differences). The gpt5parallel rung took 76 min
against 54.5 min before: validating every arm costs about 40% under full-suite load.

A top-level block whose first token is `test`
(`test name [static] [print_code] [ignore] =` and an indented body, with optional `///>` target lines above it) is a
test block: both `BlockParsing` sections skip it (`blockParsingIsTest`), so it never reaches a module and costs nothing
in a build. Cells runs it: `parse_spi` turns each block into a test cell whose program is the file up to the block plus
the body. All 370 lib/spiral tests live in their `.spi` this way; the lib loaded as a package compiles to the same C
with and without them.

`--test <name>` (CELLS-MODULE-SCOPE-TESTS) compiles one test of the entry file inside its own module and package instead
of `main`: `SpiralCompiler --test helper --backend C main.spi out.c`, or the server-tcp request
`compile<TAB><backend><TAB><input><TAB><output><TAB>test<TAB><name>`. The package is the entry file's nearest manifest,
exactly as for any build, and the file's own top-level opens apply, so a test needs neither `///- --package .` nor a
static prelude. Only the selected non-static test of the selected file parses
(`blockParsingParse` promotes it to an entry term named `"\u0001test <name>"`, which no source name can reach, so
`test helper` beside `:= helper` never collides); it sees exactly the definitions above it, and the file's `main` is not
compiled. Every other test still parses to nothing, so builds without `--test` are byte-identical. A static or missing
test is `Cannot find test <name> in file <file>`. A warm server switches selections per request: changing the selected
test reopens the file, and selecting another file reopens the previous one unpromoted.

`SpiralCompiler --check <main.spi>` parses and infers the entry's package without partial evaluation, so it is the
cheap first check before any node build, but it cannot see what only partial evaluation refuses (a match on a dynamic
closed union that misses a case passes `--check` and fails the build with `Pattern miss`). It exits 5 when the package
is rejected. `--check --cells` also infers every `///>` test cell body. A file whose tests use modules that load after
it cannot be checked in place (CHECK-CELLS-PRELUDE-STATIC); since 2026-11-21 such a file is checked in a scratch package
that loads the original package first, the way Cells builds a cell, and a rejection prints that scratch manifest
(CHECK-CELLS-FULL-COVERAGE: lib's 96 such files, all checked).

In a top-down (`.spi`) bundle, a suffixed number literal whose expected type is already that exact primitive before
unification warns `WTY-RedundantLiteralSuffix` with the unsuffixed spelling
(`x * 3i32` with `x : i32`, `takes_u64 10u64`); a literal whose suffix decides the type
(`:= f () = 10u64`, `10u64 = 10`) never warns, and `.spir` files never warn because an unsuffixed literal there takes
the default int at parse time. The build prints the entry package's own warnings, at most 50 plus a count line;
`SPIRAL_WARN_LITERAL_SUFFIX=0` turns them off (LITERAL-SUFFIX-WARN). A `Linked` case can assert that a warning is absent
with `NoWarns = '<text>'`.

In the i574n dialect a top-down definition that refers to itself without `^` is recursive when its own name is otherwise
unbound: inference that fails only because of that name is retried as a one-definition `^` group. A self-reference that
resolves to an earlier definition of the same name keeps the shadowing meaning
(`:= step n = n + 1` then `:= step n = step (step n)` is 42 for `step 40`), so every program that compiled before
compiles to the same bytes (REC-MARKER-INFER; samples `rec_inferred_self`, `rec_shadowing_keeps_meaning`).
Upstream-dialect packages keep requiring `^`.

When a unification failure's two types print identically but their nominals come from different package loads, the error
names both package directories and the likely cause, a package loaded from two paths (DUPLICATE-PACKAGE-TYPE-HINT).

The formatter is the shared `/// ## Formatter` section (2026-10-16, both cores, before the `GraphIdentity` pair):
`SpiralCompiler format <file|dir>... [--check]` formats in place or reports, `format --stdin --path <p>` serves editors
(the Zed helper's `textDocument/formatting`), and `format-corpus` runs lane A's corpus modes
(`scripts/formatter/format.ps1`). It reads the compiler's own tokens and `parse_block` results and calls nothing in
partial evaluation, so it cannot change a residual. It splits a string literal longer than 120 characters with `^^`, the
parser's compile-time literal concatenation
(`StaticStringConcat`, the `^` precedence class, right associative; the lexer's maximal tokens keep it apart from
bitwise `^^^`), because the split must compile to the same residual as the joined literal. lib's `++#` is a run-time
concatenation and does not fold literals: on C, `"fold" ++# "ed"` stays two pieces, and Rust, Gleam and Lua reject it in
a `global`, which needs a literal (CARET-OPERATOR-ORIGIN). Since 2026-10-18 `format` works through its files in parallel
(`SPIRAL_FORMAT_PARALLEL`, default half the logical CPUs; `1` is sequential) on dedicated 256 MB-stack threads. It
prints each chunk's results in file order as the chunk finishes, so output stays deterministic and a stopped run keeps
what it printed. A file that disappeared after listing prints `vanished: <path>`. A file that throws prints
`format error: <path>: <message>` and makes the exit code 2. `.history` (VS Code local history) is skipped with the
other generated directories. On lib, degree 1 and degree 4 give byte-identical listings in 226 s and 96 s. All repos
except tibia: 1,782 files would change (1,145 of them compiler samples, 79 in lib) (SPIRAL-FORMATTER note 64). Since
2026-10-20 (candidate 7) an `else if` chain that has to be re-laid becomes an `elif` chain: Spiral rejects
`else if c then` with an indented body, so `else if` could only be laid as a staircase, and the parser folds `elif` into
the same nested `RawIfThenElse`. Since pack62 a one-line then-branch written on its own `then` (or `?>`) line under its
condition stays there, the hand-written style of the pre-November-2025 code (FORMATTER-PRE-HOPAC-AUDIT); `then x` joins
the condition only when it was authored on that line, and a bare `then` before a block still ends the condition's line.
Since 2026-10-21 (evening pack, candidates 8-9) a block that fails the parse guard is retried one leaf statement at a
time, and a retry is accepted only when it parses to the same shapes and keeps the original's parenthesis count. A
parenthesized `if` inside a tuple stays on one line when it fits. `SPIRAL_FORMAT_GUARD_DUMP=<dir>` writes each block the
guard still keeps as written (original, candidate, both shape lists). The directory walk skips links (`deps\polyglot` in
dice pointed back at an ancestor and looped forever), and a block that fits as written is no longer parsed for its
shapes, so `alphabet/apps/hangul/hanja.spi`, a 465 KB table, takes 139 s instead of more than 240. Rules, checks and
numbers: the SPIRAL-FORMATTER and FORMATTER-KEEP-BREAKS backlog notes (history: `lanes/formatter/PLAN.md@0ec501fb`).

Module files are parsed on a dedicated 512 MB-stack thread
(`load_module` in the shared section, both cores; COMPILER-MODULE-PARSE-STACK, 2026-10-20). The parse used to run on the
thread-pool thread that finished `File.ReadAllTextAsync`, and `bundle_blocks` recurses once per top-level block, so a
module with about 3,500 definitions (the backlog's `state/agile.spi`) overflowed and `--check` died with 0xC00000FD.
`DOTNET_DefaultStackSize` does not reach pool threads.

Rust array create fills each slot with Default. Rc of str and Rc of dyn Fn do not implement Default, and a blanket
derive would reject heaps that never call default. codegenRust emits impl Default for a heap, a mutable heap, or a union
only when every field has a default expression. A function element is a dummy closure. hopac-20261011-062126
(compiled 146.6 s, native 180.0 s) and restore single-flight-20261011-062732 (compiled 44.5 s, native 189.5 s) each ran
the C and Rust examples suite: oracle agree 367, DISAGREE 0, 10 baseline C build-fails, broken 0, script exit 0. The 33
array samples that rustc rejected with E0599 before this impl agree. The restore Rust residuals match
single-flight-20261011-060851.

Two Rust switches landed on 2026-11-21 (RUST-ARRAY-5, RUST-STRING-SEND-ARC). The array switch is on by default since
RUST-ARRAY-5-STEP3-DEFAULT-ON (`SPIRAL_RUST_ARRAY_CELL=0` opts out); the string switch is still off by default.
The array switch lowers arrays of Copy elements (bool, i16 to i64, u16 to u64, f32, f64, char) to
`Rc<Vec<std::cell::Cell<T>>>`, so reads and writes need no RefCell borrow flag; u8, i8 and string arrays keep
`Rc<RefCell<Vec<T>>>`. Lib code that must compile with both kinds goes through the `SpiralArray<T>` and
`SpiralGrowArray<T>` traits (`sa_len`, `sa_get`, `sa_set`, `sa_to_vec`, `sa_with_slice`, `sa_from_vec`, `sa_push`),
which the last text pass inserts after `use std::rc::Rc;` only when the program calls them. A lib edit that calls the
traits breaks every consumer whose INSTALLED compiler predates the pass, so it lands only after that core is installed
on every lookup path. `SPIRAL_RUST_STRING_ARC=1` is a final text pass that turns `Rc<str>` and `Rc<[u8]>` (and the
string helpers) into `std::sync::Arc`, so strings can cross threads; check: 600 Rust rows, 230 codegen changes, 0
behaviour changes.

Rust closures that come from a named inl binding emit `{stem}_c{tag}` (`closure_apply`, now the `closure_apply_returns_zero` cell in tests/families/closure_family.spi, binds `f` and emits `fn f_c0`).
The `_c` keeps that name off a method `{stem}_{tag}`. Anonymous closures stay `closure{n}`. Other backends still emit
`closure{n}`. Both cores record the binding name on the function body during prepass. single-flight-20261011-070642
(compiled 60.7 s, native 204.3 s), hopac-20261011-071623 (compiled 135.3 s, native 190.5 s), and restore
single-flight-20261011-072251 (compiled 50.2 s, native 172.7 s) each ran the C and Rust examples suite: oracle agree
367, DISAGREE 0, 10 baseline C build-fails, broken 0, script exit 0. The restore Rust residuals match
single-flight-20261011-070642.

Kotlin, Swift and TypeScript closures use the same readable name: `{stem}_c{tag}` when the closure comes from a named
`inl` binding (`fun f_c0` / `func f_c0` / `function f_c0`), `closure{n}` otherwise. All three call `codegenClosureBody`
and take its returned source name exactly the way the Rust section above already proved, and the tag is that backend's
own closure memo index, so a nameless closure still gets a number. Kotlin/Swift prove it through their `closure_names`
memo (the same `generatedClosureName` helper), TypeScript through its `closure` join point.
single-flight-20261011-073934, hopac-20261011-095228 (compiled 129.6 s, native 1,463.6 s), and restore
single-flight-20261011-101905 (compiled 75.0 s, native 1,408.6 s) each ran
`-Backend C,Kotlin,Swift,TypeScript -Suite examples -Native`: 1052 ran, 10 build-fail, oracle agree 609, DISAGREE 0,
gpt5parallel `missing` 0, `regressed` 0, broken 0, script exit 0. The restore run reproduces
single-flight-20261011-073934 row for row (0 of 1,092 rows differ). Not accepted.

The Zig, Lean, Bend, Gleam, Lua, Wasm and Pascal closures use the same readable name: `{stem}_c{tag}` when the closure
comes from a named `inl` binding
(`fn f_c0` / `partial def f_c0` / `def f_c0` / `pub fn f_c0` / `function f_c0` / `func $f_c0` / `Tf_c0`), `closure{n}`
otherwise. All seven call `codegenClosureBody` and take its returned source name exactly the way the sections above
already proved, and the tag is that backend's own closure memo index, so a nameless closure still gets a number. Each
proves it through a `closure_names` memo (the same `generatedClosureName` helper). Gleam lowercases the name because its
function names must be lowercase. single-flight-20261011-122112, hopac-20261011-123041, and restore
single-flight-20261011-124049 each ran `-Backend C,Pascal,Zig,Lean,Bend,Gleam,Lua,Wasm -Suite examples -Native`: 1650
jobs, 12 build-fail, oracle agree 1140, DISAGREE 0, gpt5parallel `missing` 0, `regressed` 0, broken 0, script exit 0.
The 16 `native_closure_*`/`ts_closure_*` rows per backend are the only change from the closure rename. The restore run
reproduces single-flight-20261011-122112 row for row (0 of 1,650 rows differ). Not accepted.

The F# (both cores) and Python closures use the same readable name: `{stem}_c{tag}` when the closure comes from a named
`inl` binding (`let rec f_c0` / `def f_c0`), `closure{n}` (F#, anonymous) or `Closure{n}` (Python, anonymous) otherwise.
F# proves it through a `closure_names` memo (gpt5parallel `ConcurrentDictionary`, single-flight `Dictionary`) filled at
the closure join point from `closureSourceName`
(`JpBodyOwnerIdentity.body jp_body` in gpt5parallel, `snd jp_body` in single-flight, the same expression each core's
`codegenClosureBody` already uses); the emit and the `JPClosure` call site read it. Python carries a `name` field on its
`ClosureRec` taken from the source name `codegenClosureBody` already returns (it dropped with `_` before), used in the
`def` and the call site. Python is natively compared to C; F# was not at the time (`test.ps1` excluded `Fsharp` from the
native jobs until FSHARP-NATIVE-TIER, 2026-10-18), so the F# side was compile-checked by the suite and its generated
`.fsx` was run by hand: the 16 closure samples `dotnet fsi` exit 0. single-flight-20261011-140929,
hopac-20261011-141813, and restore single-flight-20261011-142157 each ran
`-Backend C,Fsharp,Python -Suite examples -Native`: 814 jobs, 41 error, 1 timeout, oracle agree 19, DISAGREE 0,
gpt5parallel `missing` 0, `regressed` 0, broken 0, script exit 0. The only residual changes are the closure names: F#
`portable_convert_parse` (`closure1` -> `ok_c1`, `closure3` -> `error_c3`, the tracked `.fsx` diff) and the Python rows
`portable_convert_parse`, `ts_closure_capture`, `ts_closure_return`, all of which still agree with C. The restore run
reproduces single-flight-20261011-140929 row for row (0 of 814 rows differ). Not accepted.

The C closures use the same readable name: `{stem}_c{tag}` when the closure comes from a named `inl` binding
(`int32_t f_c0`; `closure{n}` otherwise). `codegenClosureBody` already returned the source name
(the C section dropped it with `_` before); `ClosureRecC` now carries a `name` field and the closure body function is
`generatedClosureName x.name x.tag`. The env struct `Closure{i}`, the factory `ClosureCreate{i}` and the two decrefs
stay tag-keyed, exactly as Zig keeps `ClosureEnv{tag}`/`closureCreate{tag}`. single-flight-20261011-152506,
hopac-20261011-153643, and restore single-flight-20261011-154343 each ran
`-Backend C,Rust,Pascal,Python -Suite examples -Native`: 1276 jobs, 1196 native ran, 12 build-fail, oracle agree 745,
DISAGREE 0, gpt5parallel `missing` 0, `regressed` 0, broken 0, script exit 0. The only residual changes are the C
closure body names on the 99 `samples/*/main.c` that define a closure
(e.g. `closure_apply` (tests/families/closure_family.spi) `ClosureMethod0` -> `f_c0`, `closure_curry` (same file) -> `closure1`); every backend still agrees with C. The
restore run reproduces single-flight-20261011-152506 row for row (0 of 1276 rows differ). Not accepted.

Since 2026-10-18 a C closure embeds its function header: `struct Closure{i} { Fun{t} base; captures }`, and its decref
and body take `Fun{t} * self` and cast to `Closure{i} *`. `ClosureCreate` returns `&x->base`, and header fields are read
through `x->base`. Before, `Closure{i}` repeated `Fun{t}`'s fields and was returned as `(Fun{t} *) x`, so `refc` was
written through two struct types. That is a strict-aliasing violation: once inlined at `-O2`, gcc miscounted, and under
mingw 16.2 (UCRT) `native_closure_recursive_capture` freed early and died with 0xC0000374, while msvcrt's heap hid it
(SPIRAL-C-UCRT-HEAP; `-O2 -fno-strict-aliasing` exits 42).

The Gleam backend (`codegenGleam`, shared section, both cores) keys `TyConv` on the source primitive instead of the
target alone: an int-to-int conversion now wraps to the target width
(`spiral_wrap_signed`/`spiral_wrap_unsigned`, matching C's narrowing cast) instead of `float.truncate`, which
type-errored when the source was already an Int
(the u64 narrowing `!!!!Conv` to i32 emitted `float.truncate(v3)` and Gleam rejected it: Expected type Float, found
Int); float-to-float is the identity; bool sources convert. Lua's `TyConv` already guarded on `from_float`, so only
Gleam had the bug. `samples/native_closure_union_rec` (a recursive union with closure fields whose u64 sum narrows to
i32) joins the Gleam list in `tests/matrix.psd1` and now runs exit 70, agreeing with C; it was a `build-fail` before.
single-flight-20261011-161408 and its restore single-flight-20261011-163104 each ran
`-Backend C,Gleam -Suite examples -Native`: 609 jobs, 579 ok, 29 error, 1 timeout, 569 native ran, 10 build-fail, oracle
agree 126, DISAGREE 0, broken 0, script exit 0; the restore reproduces the first run row for row (0 of 609 rows differ).
hopac-20261011-162530 ran the same suite: 609 jobs, 579 ok, 30 error, 0 timeout, 569 native ran, 10 build-fail, oracle
agree 126, DISAGREE 0, gpt5parallel `missing` 0, `regressed` 0, script exit 0; no Gleam row differs from single-flight
(the only cross-core differences are the pre-existing C residual hashes, the format_any/float_nan/utf8 block). The only
new output is the untracked `samples/native_closure_union_rec/main.gleam`; every other Gleam output is byte-identical.
Not accepted.

`samples/native_float_infinity` joins the Gleam list in `tests/matrix.psd1` with a `Known` entry, because BEAM floats
are never infinite or NaN: matching a `0x7FF0000000000000` float bit-pattern against `<<X:64/float>>` fails (`nomatch`),
the same bytes fed to `erlang:binary_to_term` raise `badarg`, and `math:pow(2.0,1024.0)` raises `badarith`, so
`!!!!Infinity` has no Gleam residual that compiles and the emitted file stops at `Unknown variable`
(1,272 bytes, `main.gleam` still written). The row scores `known` on both cores (its C row runs exit 0). `litGleam`'s
`infinityf`/`nanf` emission is deliberately unchanged: a clean fix there would make the residual a Spiral compile error
instead of a `build-fail`, and the row is meant to be masked by the table entry, not to stop compiling.
`native_float_nan_is` and `ts_float_nan` pick Gleam through their `!!!!BackendSwitch` arms, so they stay off the Gleam
list as they do for Zig, Lean and Wasm. single-flight-20261011-174150, hopac-20261011-174720 and restore
single-flight-20261011-175313 each ran `-Backend C,Gleam -Suite examples -Native`: 610 jobs, 580 ok, 569 native ran, 11
build-fail, oracle agree 126, `known` 1, DISAGREE 0, gpt5parallel `missing` 0, broken 0, script exit 0; the restore
reproduces single-flight-20261011-174150 row for row (0 of 610 rows differ). The only new output is the untracked
`samples/native_float_infinity/main.gleam`. Not accepted.

Gleam union matches (`codegenGleam`'s `TyUnionUnbox`, shared section) are always exhaustive. A match with a fallback
emits it as `_ ->`. A match without one emits no `_` arm when it names every case of a single scrutinee's union, and
otherwise `_ -> panic as "spiral: union case ruled out by partial evaluation"`: partial evaluation already ruled the
missing cases out, as in a second `match` inside an enclosing `| _ =>` branch. Before, such a match emitted only the
remaining arms, which Gleam rejects as inexhaustive, or, with one remaining case
(a single-case union returned by an `inl`, or a union narrowed to one case), repeated that case's body as a `_ ->` arm
whose pattern variables are unbound there (Gleam: Unknown variable). Both came from compiling
`rig/apps/cells/notebook_document.spi`. Bend had the narrowed shape as a codegen error
(`A union unbox misses a case and has no fallback`) and now emits the ruled-out case as `IO.die(<result>, 3, "")`. Since
pack-1r (2026-10-16) Bend also matches over several scrutinees (union structural equality): one nested `match` per
scrutinee, and a case whose tag differs from the first scrutinee's goes to the fallback, like C's `-1`. Every other
backend already handled both shapes. `samples/gleam_match_narrowed` (exit 61) and `samples/gleam_match_single_case`
(exit 49) reproduce them on the Gleam, Lua, Bend, Lean, Wasm, Kotlin, Swift and Zig lists, and every backend agrees with
C. Since pack-1w a match over several scrutinees ends with one wildcard per subject (`_, _ ->`), which Gleam requires.
Since pack-1x a union case's constructor position is looked up by name in the union's own case list
(a GADT-indexed union holds only its reachable cases, so the full tag overran it), string and char order is
`string.compare` against `order.Lt`/`order.Gt` (Gleam's `<` is Int-only), and float literals with an exponent are
written `1.0e18` (Gleam rejects .NET's `1E+18`).

The Gleam prelude emits each helper with the operation that needs it, and only `spiral_halt` and the `erlangMath`
functions stay Erlang-only. `spiral_math_pow` (float `Pow`) is `float.power`, which panics outside the real domain where
Erlang's `math:pow` raised `badarith`, so it builds for the JavaScript target too. Integer `Pow` gets
`spiral_int_power`, string length gets `spiral_string_length` alone, and index and slice get `spiral_halt` with their
helpers. Before, `spiralIntegers` bundled `@external(erlang, "math", "pow") pub fn spiral_math_pow` into every program
that wrapped an integer, and `gleam build --target javascript` rejects a public function without a JavaScript
implementation. That broke `apps/near_wallet` in CI ("Unsupported target"). Its regenerated `near_wallet.gleam`
now builds for JavaScript, and a float `**` trial returns the same values on both targets
(`2 ** 3`, `4 ** 0.5`, `-2 ** 3`). Since pack 7 `spiral_halt` has a JavaScript implementation too
(`node:process` exit 3) and log, exp and sqrt go through `gleam/float`
(`float.logarithm`, `float.exponential`, `float.square_root`), so they build for both targets. The Erlang-only externals
that remain are tanh, sin and cos
(gleam_stdlib has no portable versions, and tanh through `float.exponential` loses relative precision near 0, so its
digits would disagree with the C oracle) and arrays and refs (process dictionary, `make_ref`). No JavaScript-target
Gleam project in the repo reaches them.

`DeadPureLetElision` (shared section, both cores) also drops a dead `Dyn`
(`inl ~x = ...` whose value only another backend's `!!!!BackendSwitch` arm used) and a dead `if`, union unbox or int
switch whose branches contain only pure statements (`pureBranchingOp`). Across `samples/*/main.c`, `gcc -O0 -c -Wall`
set-but-unused warnings went from 46 in 12 files to 31 in 2. `samples/folder_index_module` keeps `v0 = 0`, which comes
from a macro (`$'0'`): macro text is opaque, so the pass never treats it as pure.
`samples/mega_omniledger_erp_kernel/runtime_native` keeps its warnings for two reasons. Several are components of
multi-destination lets (`v640..v648` from one `if`), and a let-level pass cannot drop one component without changing the
destination's shape on every backend. The single-variable chains (`v24 = v23 + 1ll`) have no printed use in any backend,
and the reference that keeps them live has not been found.

Ladder for the three changes above: single-flight-20261012-115551, hopac-20261012-122842 and restore
single-flight-20261012-133540 (`-Suite all -Native`, six FOR-D repros filtered out). Each run had 3,793 rows, native
2,745 ran, 11 build-fail, oracle agree 2,278, DISAGREE 0, baseline parity 3,651, `parity-residual-differs` 118, new 24,
no `regressed` or `missing`. gpt5parallel and the restore match the first rung row for row
(0 of 3,793 rows differ, residual hashes included).

The 118 changed residuals:
- Gleam (94): prelude helpers dropped or moved; `frontier_try_item` also loses its dead `Dyn` lets.
- Dead `Dyn` lets dropped (17): `frontier_try_item` on F#, Rust, Pascal, Zig, Wasm, Lean, Bend and Lua, plus 9 C rows
  (`frontier_try_item`, `ebpf_minkey`, `python_macro_annotations` and six `rust_*`).
- `mega_brzozowski_derivatives/indexed_dfa_state_cardinality` (5): dead pure unboxes dropped on C, Rust, Pascal, Zig and
  Wasm, with backend temporaries renumbered.
- `mega_omniledger_erp_kernel` F# (2): dead pure unboxes dropped.

Accepted 2026-10-12 18:17 from single-flight-20261012-174720, which ran on the main cache with the laddered binaries. It
reproduces the ladder's restore rung on every row's compile, residual, native, exit, stdout and oracle, except 29 rows
(Calyx 9, Wgsl 20): they are `no-toolchain` in the dev cache and ran in the main cache, agreeing with C, with identical
residuals. The `EXPECTED.tsv` delta is exactly the 118 residual-only changes and the 24 new rows; no row was removed and
nothing else changed. `-Accept` skips timed-out rows: they keep their previous oracle entry. Two earlier attempts were
stopped under memory pressure: in the first, every compile timed out. A compile that times out leaves its output file
empty (`abi_external/main.c`), so restore outputs after a stopped run.

The host takes `--default-int i8|i16|i32|i64|u8|u16|u32|u64` and `--default-float f32|f64` anywhere on its command line,
in every mode (`--backend`, `--batch`, `--server`, `build-file`). They set `SPIRAL_DEFAULT_INT` / `SPIRAL_DEFAULT_FLOAT`
for the process. `startupParse` (shared section, both cores) takes its defaults from those variables before falling back
to `i32` and `f64`, so every `DefaultEnv` the host creates sees the same defaults. The defaults decide the
`int`/`float`/`uint` type names and unsuffixed literals: with `--default-int i64 --default-float f32`,
`inl ~x : float = 1.5` and `inl ~n : int = 3` emit `float32 = 1.5f` and `int64 = 3L`. An unknown value exits 2 with the
allowed list.

The Zig backend (`codegenZig`, `--backend Zig` / `.zig`, 2026-10-06) is being brought up toward the hub role: a sample
Since pack-1w a unit macro is a statement (`text;`, or a `{ ... }` block as written) instead of `_ = text;`, so
assignment, `break` and `continue` macros work (`while_control`, `while_loop` and the `native_cube_*` frames).
gets a Zig row when `tests/matrix.psd1`'s `Zig` list names it (C is its oracle, like Rust's and Pascal's). The native
tier builds it with `zig build-exe -O ReleaseFast --stack 1073741824`
(~2 s; Zig's self-hosted `-fno-llvm` linker ignores `--stack` and leaves 16 MB, ReleaseSafe takes ~16 s) since the
prelude writes through the OS directly and replaces the default panic handler
(std.Io.Threaded and the debug-info readers were 302 of 307 LLVM functions; cube: 0.15 s run vs C 1.34 s). Not
supported yet: value-level `!!!!BackendSwitch` records without a `Zig` key, stack mutable
layouts, C-only macros. Every program runs `spiralMain` on a 1 GB `std.Thread` (deep mutual recursion, as Rust), which
also
holds under `-fno-llvm`, where `--stack` is ignored. In lib/spiral, backend-specific code is a `run_target` match
(`| Rust => fun () => ...`, `| Zig => fun () => ...`, `| _ => fun () => <default>`). Since 2026-10-16 `union backend`
has a case for every backend key
(`Zig`, `C`, `Lean`, `Pascal`, `Wasm` and `Bend` included; `Kotlin` and `Swift` since pack-1u, together with their keys
in `backend_switch`'s outer dispatch and fallback markers) and `run_target_args'` maps
each key, so the `| _ =>` default really covers every backend that has no arm. On 400 generated functions the complete
union
compiled ~15-28% slower than the old 7-case one and still faster than a record that lists every key. A guard chain
(`if is_zig () then ... else`) in front of a dispatch is drift; a standalone binary predicate such as `is_rust ()` is
fine.
Validating the other arms still runs the globals they reach; `backend.rust_type` emits its
F# aliases through that path, so the validation must keep them. Since 2026-10-18 (BACKEND-SWITCH-GLOBALS-LEAK) both
cores pass every backend's output through `UnusedGlobals.prune`
(shared `CodegenUtils` section, called in each core's `build`): a global whose text starts with a keyword declaration
(`fn`, `func`, `fun`, `function`, `def`, `const`, `let`, `var`, `type`, `struct`, `class`, `enum`, `interface`,
`module`, after optional `pub`/`export`/`local`/`static`/`inline`/`async`) and whose declared name occurs nowhere else
in the output is removed, repeated until nothing else drops; only a single-item global is a candidate (its only column-0
lines are the declaration and closing braces, and it never says `pub` or `export`, since exported items such as rig's
`rust_global` blobs have callers in other crates); imports, includes, attributes, comments, other C definitions,
multi-item blobs and the head of a multi-part global are always kept.

The Lean 4 backend (`codegenLean`, `--backend Lean` / `.lean`, 2026-10-07) emits one `mutual` block of `partial def`s
Since pack-1w a program whose types hold an `IO.Ref` gets an `Inhabited (IO.Ref α)` instance
(an `opaque` default implemented by `unsafeCast`, with a `Nonempty` axiom; it is only a placeholder that is overwritten
before use), so `deriving instance Inhabited` works for heap layouts that hold arrays; programs without one are
unchanged. Since pack-1x types are emitted in dependency order (Tarjan's strongly connected components over the type
names each declaration mentions), and only a real cycle becomes a `mutual` block, so a field `IO.Ref M0` of a structure
that `M0` does not mention is no longer a nested occurrence the kernel rejects; f32/f64 conversions use
`Float32.toFloat` / `Float.toFloat32`. Since pack-1y a program with a function body over 400 lines starts with
`set_option maxRecDepth 100000` (2,000 chained `let mut`s exceeded the elaborator's default depth); lib `convert` has
Lean arms (`spiralParseIntBase`, `spiralParseInt?` over `trimAscii`, with a leading `+` accepted like C's `strtol`).
in `IO` do-notation: every local is a `let mut`, self tail calls become `repeat`/`continue`, `!!!!While` a `repeat` with
`break`, and `main : IO UInt32` returns the program's i32. A sample gets a Lean row when `tests/matrix.psd1`'s `Lean`
list names it; the native tier runs it with `lean +leanprover/lean4:v4.35.0 --run`
(elaboration ~2 s; stable 4.34.1 was ~7 s; the toolchain comes from elan,
`SPIRAL_LEAN` or `ELAN_HOME`). Arrays are `IO.Ref (Array α)` (aliased like C's), unions `inductive U<tag>`, heap
layouts `structure H<tag>`, mutable layouts `IO.Ref M<tag>`, closures partially applied `closure<tag>` defs, strings
indexed and sliced by UTF-8 byte (`String.Pos.Raw`). `lean --run` prints elaboration errors on stdout, so the
generated file turns the linters off and the matrix scores a `.lean:<line>:<col>: error` as a build failure. A union
case
field holding a closure that returns the union itself would be a non-positive occurrence the kernel rejects, so such a
field is a `NonScalar`, built with `spiralBox` and read back with `spiralUnbox`
(opaque defs implemented by `unsafeCast`,
emitted only when a program has such a field; LEAN-BACKEND, 2026-10-19). Not supported yet: stack layouts, C-only
macros,
value-level `!!!!BackendSwitch` records without a `Lean` key, and a closure field that reaches its union only through
another union of the same recursive group.

The Lua backend (`codegenLua`, `--backend Lua` / `.lua`) targets Lua 5.1, the World of Warcraft dialect, which has only
doubles. Since 2026-10-15 i64/u64 stay exact: a 64-bit value is a plain Lua number while its magnitude is below 2^53 and
a `{hi, lo}` pair of 32-bit halves beyond that, and every 64-bit operation
(arithmetic, division and remainder, comparisons, bitwise ops, shifts, conversions, printf) goes through one
`spiral_w64` helper table that is emitted only when the program uses a 64-bit operation. Literals of 2^53 or more emit
halves. A sample gets a Lua row when `tests/matrix.psd1`'s `Lua` list names it (C is its oracle);
`samples/lua_wide_integers` checks the edge cases against C. `mega_brzozowski_derivatives/runtime_bench` agrees with C
but stays a `Known` row, because its ~17 s run is too close to the 20 s row timeout under suite load. Since 2026-10-18
an integer `!!!!Conv` below 64 bits wraps to the target width unless every source value fits the target
(same signedness and no fewer bits, or unsigned into a wider signed type): `i32` to `u32` and back was a plain copy, so
`ebpf_conv` exited 2. A closure with several domain variables unpacks its argument table into them; it unpacked into
`_`, so the body read nil (`native_prototype_record_callback` and its two package variants exited 1).

The Python backend (`CodegenPython`, an upstream-mapped section) gets a row when `tests/matrix.psd1`'s `Python` list
names it (C is its oracle; 405 rows since pack-1s). Since pack-1s its integers follow C: `+`, `-`, `*`, `<<`, negation,
`~` and integer conversions wrap to the operand's width through `spiral_wrap(x, bits, signed)`, and integer `/` and `%`
truncate toward zero (`spiral_div_trunc`, `spiral_mod_trunc`); each helper is emitted only when a program uses it.
Primitive arrays are `cp.zeros`: `cp.empty` handed back reused memory, so `array_create_reads_zero` (now a cell in tests/families/array_family.spi) read stale values.
Since pack-1u, strings index, measure and slice by UTF-8 byte like C
(`spiral_string_length`, `spiral_string_index`, `spiral_string_slice`, with an `isascii()` fast path and
`surrogateescape` for the rest; a slice out of bounds or cutting a UTF-8 sequence exits 3 like C's abort), and lib
`length'` and `index_of` return byte counts; each generated module raises `sys.setrecursionlimit(1 << 30)` at import, so
deep mutual recursion runs (CPython 3.12 frames do not use the C stack, and the matrix shim imports the module without
running its `__main__` block).

F# rows run natively since 2026-10-18 (FSHARP-NATIVE-TIER): the native tier copies each `main.fsx` into the row's bin
directory with `|> fun x -> match box x with :? int32 as code -> exit code | _ -> exit 0` appended
(the generated script ends in a bare value, so `fsi` alone always exits 0) and runs `dotnet fsi --quiet --exec` with the
cache's SDK (`Get-SpiralNativeTools` `Dotnet`, 60 s). An `error FS` in its output is a `build-fail`; otherwise exit and
stdout are scored like every other backend, against C where the sample has a C row. The 10-17 prototype over 543
compile-ok rows took 37 min at 2 lanes (median 7.2 s under load), and the native memo replays unchanged rows afterwards.

A local that a macro assigns (a `!a <- !b` arm of `!!!!BackendSwitch`) is emitted as `let mutable` in F#.
`macro_assigned_binds` collects every term followed by `<-` text, through While/If/Do/unbox/switch bodies, once per
emitted method, closure and main. Only programs whose macros assign change F# text
(FSHARP-MACRO-MUTATION: `while_loop` builds and agrees; `while_control` is Known, since F# has no `break`/`continue`).

The Bend backend (`codegenBend`, `--backend Bend` / `.bend`) gets a row when `tests/matrix.psd1`'s `Bend` list names it
(C is its oracle). The native tier runs the Bend 2 toolchain from source with Bun
(`bun <cache>/toolchains/bend/bend2/main.ts main.bend`, `BEND_NO_TELEMETRY=1`). Since pack-1s it also sets
`BUN_JSC_maxPerThreadStackUsage=16777216`: JavaScriptCore's default limit overflowed on `typecheck_long_let_body`'s
2,000 chained lets (bend2 printed `Error: the machine stack overflowed` and exited 1), and 16 MB stays inside the 18 MB
stack bun.exe 1.4.3 reserves. Since pack-1u, a macro that returns a value is emitted as `IO.pure(<type>, <text>)`; unit
macros (statements) are still rejected.

The WebAssembly backend (`codegenWasm`, `--backend Wasm` / `.wat`, 2026-10-08) emits one WAT text module that the native
tier
runs with `wasmtime run -W max-wasm-stack=1073741824` (WASI `fd_write`/`proc_exit` only). A sample gets a Wasm row when
`tests/matrix.psd1`'s `Wasm` list names it (C is its oracle). Scalars map to the four value types
(sub-word ints narrowed
after arithmetic, unsigned ops `_u`, float to int with `trunc_sat`); join points are funcs, self tail calls `loop`/`br`,
`!!!!While` `block`/`loop`. Unions, heap and heap mutable layouts, arrays and closures are i32 pointers into linear
memory (a
bump allocator, never freed): a union is `[tag][8-byte slots]`, an array `[len][stride 8 x fields]`, a closure
`[table index][captures]` called through `call_indirect`. Strings are `[len][utf-8 bytes]`; the prelude has concat, eq,
slice (exit 3 on bad bounds or a cut UTF-8 sequence), int/bool/char to string, strtol-like parsing, and software
exp/log/sin/cos/tanh/pow/atan2 (~1 ulp; WASM has no such instructions). Decimal text to f64 is `$parse_f64`, guarded
by `$float_text_ok` (the TypeScript arm's grammar): Clinger's exact fast path, otherwise exact big-integer division
rounded half to even, so it is correctly rounded (COMPILER-WASM-PARSE-F64). String order is `$str_cmp` (unsigned bytes,
then
length, C's `strcmp` on UTF-8), and `<`/`<=`/`>`/`>=` on strings compare its result with 0 (`samples/string_ord`, exit 0
like C; a `$str_cmp` forced to return 0 exits 1). Only the prelude functions a program calls are
emitted (`call $name`, transitively). Not supported yet: stack mutable layouts, C-syntax macros in samples.

The WGSL backend (`codegenWgsl`, `--backend Wgsl` / `.wgsl`, 2026-10-10) emits one compute shader. The native tier runs
it with `spiral-wgsl`
(wgpu 30, `tests/native-shims/wgsl-run`, `SPIRAL_WGSL_RUN` or the cache `toolchains/wgsl-run/release` binary): bind
group 0 binding 0 is a read-write storage buffer `SpiralIo { code: i32, pad0..2: u32 }`, entry point `main` writes the
program's i32, and the runner exits with that code and prints nothing. No adapter, including the fallback adapter, is
`wgsl error: no WebGPU adapter` and exit 3 (`no-toolchain`). A validation error is exit 2 (`build-fail`). A sample gets
a Wgsl row when `tests/matrix.psd1`'s `Wgsl` list names it (C is its oracle). Scalars are i32, u32, f32, and bool; char
shares i32. Join points are functions, and parameters are copied into `var`s because WGSL arguments are immutable.
Self-tail calls become `loop`/`continue`. A value-returning loop is followed by a dead `return` of zero, because the
validator treats fallthrough after a loop that never breaks as a valueless return. `!!!!While` is `loop` with `break`.
Shift counts are `u32` (`>>` on i32 stays arithmetic). Tuple returns are flattened structs (`SpiralTupleN`), projected
field by field at the call. Macros are emitted as text, so a `Wgsl` arm of `!a = !b` is an assignment and
`break`/`continue` macros work inside a loop. A union whose cases carry no payload is a `u32` tag, and any other
non-recursive union a `SpiralUnionN` struct (`tag: u32` plus one field per case payload value). Arrays live in one
`spiral_heap` storage buffer of `u32` words
(`[len][elements]`, an element's values flattened into words, i32/f32 bitcast and bool as 0/1). Not supported yet: f64,
i64/u64, sub-word integers, recursive unions, strings, closures, heap and mutable layouts, globals, failwith, recursion
that is not a self-tail call, and `!!!!BackendSwitch` records without a `Wgsl` key.

The Calyx backend (`codegenCalyx`, `--backend Calyx` / `.futil`, 2026-10-10) emits one component per join point for the
integer subset. The native tier runs it with cider
(`cargo +1.90 -p cider`, `SPIRAL_CIDER` or the cache `toolchains/calyx-src/target/release` binary) and converts the
binary memory dump with auxin (`-f cider -t json`). `component main` writes the program's i32 into
`@external spiral_io`, a `comb_mem_d1(32, 1, 1)`, and the runner exits with that code and prints nothing. A sample gets
a Calyx row when `tests/matrix.psd1`'s `Calyx` list names it (C is its oracle). Locals are `std_reg` cells, one group
per assignment. Signedness matters for comparisons, division, remainder, and arithmetic right shift; add, subtract, and
multiply use the two's-complement primitives. Self-tail calls are a `while` on a go register. Tuple locals hold one
register per component and a tuple-returning method exposes its components as `out0`..`outN` ports (2026-10-15). Since
pack 13 (accepted 2026-10-20) i8/u8/i16/u16 are registers of their own width, and i64/u64 too (CALYX-BACKEND). An
integer conversion is a copy at the same width, `std_slice` when it narrows, `std_pad` when it widens an unsigned value,
and `std_pad` followed by `std_lsh` and `std_srsh` by the width difference when it widens a signed one
(cider has no `std_signext`). An `if` or `while` condition on an integer compares it with a zero of its own width, and a
shift count of another width is resized to the shifted value's width first. Not supported yet: f32/f64, macros, strings,
unions, arrays, closures, heap references, globals, failwith, and recursion that is not a self-tail call.

The Kotlin backend (`codegenKotlin`, `--backend Kotlin` / `.kt`, 2026-10-10) emits top-level functions and exits through
`System.exit` of main's i32, printing nothing. The native tier compiles every Kotlin row of a run in one warm JVM before
the native lanes start: `tests/native-shims/kotlin-server/KotlinServer.java`
(launched from source on Temurin JDK 25, the Kotlin 2.4.21 lib jars on its classpath from `SPIRAL_KOTLINC`, Scoop
`~/scoop/apps/kotlin/current` or the cache `toolchains/kotlinc`) reads `source<TAB>classes` lines and calls
`K2JVMCompiler` in process with `-no-stdlib -no-reflect` against `kotlin-stdlib.jar`; each lane then runs
`java -cp kotlin-stdlib.jar;classes MainKt`. A Kotlin row went from about 22 s (a cold JVM and compiler per file plus
`-include-runtime`) to a median of 285 ms (single-flight-20261012-050734), and a full single-flight suite from about 50
to about 26 minutes. A sample gets a Kotlin row when `tests/matrix.psd1`'s `Kotlin` list names it (C is its oracle; 425
rows since pack-1q). Scalars: i8/i16/i32/i64 are `Byte`/`Short`/`Int`/`Long`, the unsigned ones
`UByte`/`UShort`/`UInt`/`ULong`, f32/f64 `Float`/`Double`, char shares `Int`. Small-integer arithmetic is computed as
`Int` and narrowed back (`toByte`, `toShort`, `toUByte`, `toUShort`), matching C's promotion and store; shifts widen to
`Int`, `Int.shr` is arithmetic and a `UInt` shift count is converted to `Int`; bitwise ops are the infix
`and`/`or`/`xor`, `inv`, `shl`, `shr`. Strings are UTF-8 bytes: length, index (the sign-extended byte, C's signed char)
and slice go through `spiralStringLength`/`spiralStringIndex`/`spiralStringSlice`; concat is `+`, equality and order
`==` and `<`. Arrays are `Array<T>`; create fills the element's zero; index and update are unchecked like C, with `Int`
index and length. Unions are a sealed interface plus one case class per case (fields `f0`, `f1`, ...), matched on `tag`
and cast; a local's zero is the first case built from zeros. Heap and mutable layouts are classes (a mutable cell is the
same object in a callee); a closure is a local function wrapped in a lambda; tuple returns are flattened `SpiralTupleN`
classes. Join points are functions; self-tail calls are `while (true)` / `continue` with a dead `return` of zero;
`!!!!While` is `while (true)` with `break`; macros are emitted as text, so a `Kotlin` arm of `!a = !b` is an assignment
and `break`/`continue` macros work inside a loop. `failwith` prints to stderr and exits 1 (`System.err.println`,
`System.exit(1)`), matching C's `EXIT_FAILURE`. Coverage is any nesting of those layouts, unions, arrays, tuples and
closures that the matrix list exercises. Proof: single-flight-20261011-034849 (Kotlin 245 of 246 agree; `mut_f32_text` (now a cell in tests/families/mut_family.spi)'s
hung-output DISAGREE agreed on rerun single-flight-20261011-042021), hopac-20261011-042553 (agree 492 with Swift,
DISAGREE 0; its NATIVE-DIFF was `managed_string_invalid_utf8_slice` C timing out while abort waited on WerFault, fixed
by the runner setting SEM_NOGPFAULTERRORBOX before native children: rerun hopac-20261011-045709 exits 3 in 0.4 s),
restore single-flight-20261011-045745 (Kotlin 246 agree, Swift 246 agree, DISAGREE 0). Since pack-1q (2026-10-16):
`main` runs `spiral_main` on a `Thread` with a 1 GB stack, because the JVM has no tail calls and a 1,000,000-deep mutual
tail recursion of join points needs it (a unit main is called too); a recursive union's zero may refer to itself through
`UHn_Zero`, an `object` with tag -1 that is emitted only when a zero needed it, so non-recursive unions are unchanged; a
join point that returns a record flattens it through `ty_to_data`; f32/f64 `Sqrt`/`Log`/`Exp`/`Tanh`/`Sin`/`Cos` are
`kotlin.math` calls and `Pow` is `Math.pow` (f32 through `Double`); an array element of several values is a
`SpiralTupleN`; a union unbox over several scrutinees dispatches on the shared tag, or -1 when the tags differ, like C.
Not supported yet: a closure that calls itself, a function type other than a plain arrow, a recursive layout, a stack
layout, a ref layout, and `!!!!BackendSwitch` records without a `Kotlin` key. Since 2026-10-18 `global` text is emitted
once, in first-use order, at the top of the file (imports and top-level declarations). Since pack-1r: `Printf` writes
the UTF-8 bytes of the shared `printf_pieces` text with `System.out.write` and flushes (`%d` is `toString()`, so
unsigned values print like C's `%u`), and a unit tail inside a self-tail loop returns instead of looping again
(`wgsl_unit_self_loop` spun forever). Since pack-1s, i64/u64 convert to and from f32/f64. Since pack-1u, lib code
reaches its Kotlin arms: `math` (floor, ceil, round half to even, atan2, log_base), `console.write_line`/`write` (UTF-8
bytes through `System.out` plus flush), `convert` (`convert_i32_base`, `convert_i32`, `try_convert`) and string append.

The OpenQASM 3 backend (`codegenOpenQasm`, `--backend OpenQasm` / `.qasm`, 2026-10-10) emits the classical subset:
`OPENQASM 3.0;`, one `def` per join point, and `output int[32] spiral_io` assigned from main (or `0` when main is unit).
The program prints nothing. The native tier runs `qasm-run`
(`SPIRAL_QASM_RUN` or the cache `toolchains/qasm-run` binary), the Spiral simulator in
`tests/native-shims/openqasm-run` compiled with `--backend Rust` from `qasm_main.spi` and built with `rustc -O`;
without it the rows are `no-toolchain`. That simulator wraps `int[32]` and `uint[32]`, divides and takes remainder
toward zero, shifts signed values arithmetically and unsigned values logically (the count keeps its low 5 bits), rounds
`float[32]` after every operation, and exits with `spiral_io`. Stderr containing `qasm error:` is a build failure. A
sample gets an OpenQasm row when `tests/matrix.psd1`'s `OpenQasm` list names it (C is its oracle). The list is the 16
non-tuple names from the Kotlin set plus `samples/tuple_pair`, `samples/ebpf_nest3`, `samples/ebpf_tacc`,
`samples/ebpf_t2` and `samples/ebpf_t3`. Scalars are `int[32]`, `uint[32]`, `float[32]`, and `bool`; char shares
`int[32]`. Self-tail calls are `while (true)` / `continue`, with a dead `return` of zero after the loop. `!!!!While` is
`while (true)` with `break`. Binary operators are parenthesized. Bool converted to an integer is
`(if cond { 1 } else { 0 })`. Tuple support is a deliberate extension beyond standard OpenQASM 3, which has no tuple or
multi-value type; the local simulator accepts it, so the emitted code is not portable OpenQASM. A tuple domain flattens
to one parameter per element and a tuple return is flattened: a `def` returns `(T1, T2, ...)`, a call destructures with
`v0, v1 = f(...)`, a nested tuple flattens recursively, and a tuple-returning self-tail loop's dead return is
`return 0, 0, ...;`. Macros are emitted as text, so an `OpenQasm` arm of `!a = !b` is an assignment and `break` /
`continue` macros work inside a loop. single-flight-20261011-125450, hopac-20261011-130419, and restore
single-flight-20261011-130704 each ran `-Backend C,OpenQasm -Suite examples -Native`: 504 jobs, 10 build-fail, 21
OpenQasm rows all agree with C, DISAGREE 0, gpt5parallel `missing` 0, broken 0, script exit 0. The restore run
reproduces single-flight-20261011-125450 row for row (0 of 504 rows differ). i64/u64 are `int[64]`/`uint[64]`
(2026-10-14), and f64 is `float[64]` with literals in round-trip form, int/f32/f64 conversions as casts, and the `sqrt`,
`exp`, `log`, `sin`, `cos` and `pow` builtins, which the simulator implements (2026-10-15). i8/u8/i16/u16 are
`int[8]`/`uint[8]`/`int[16]`/`uint[16]` (OPENQASM3-BACKEND, 2026-10-19): the simulator wraps each at its width, and a
sub-word value shifted by a count of another type keeps the count's low 5 bits, as C's promotion to int does. Since pack
7, NaN and infinity literals are constant float expressions, because OpenQASM 3 has no literal for them:
`(1e308 * 10.0)` is infinity, `(-(1e308 * 10.0))` its negation and `((1e308 * 10.0) - (1e308 * 10.0))` NaN, for
float[32] and float[64] alike
(the simulator keeps a literal at double precision until it meets a typed value, so the product overflows before any
float[32] rounding), and `NanIs` is `(a != a)`. Not supported yet: strings, unions, arrays, closures, heap references,
globals, failwith, recursion that is not a self-tail call, and `!!!!BackendSwitch` records without an `OpenQasm` key.

The Swift backend (`codegenSwift`, `--backend Swift` / `.swift`, 2026-10-10) emits top-level functions and exits through
`exit` of main's i32, printing nothing. The native tier is Windows `swiftc` 6.4
(`SPIRAL_SWIFTC`, or `%LOCALAPPDATA%\Programs\Swift\Toolchains\6.4.0+Asserts\usr\bin\swiftc.exe`): `-O -sdk` against the
6.4 `Windows.sdk` (`SPIRAL_SWIFT_SDK`, or `Platforms\6.4.0\Windows.platform\Developer\SDKs\Windows.sdk`), then the exe
with `swiftCore.dll` on `PATH` (`SPIRAL_SWIFT_RUNTIME`, or `Runtimes\6.4.0\usr\bin`); `import CRT` provides `exit`. A
sample gets a Swift row when `tests/matrix.psd1`'s `Swift` list names it (C is its oracle; 424 rows since pack-1q).
Scalars: `Int8`/`Int16`/`Int32`/`Int64`, `UInt8`/`UInt16`/`UInt32`/`UInt64`, `Float`/`Double`, char shares `Int32`.
Integer add, subtract and multiply wrap (`&+`, `&-`, `&*`), `/` and `%` are plain, `<<`/`>>` take an `Int32` count;
conversions are `Double(_:)`, `Int64(_:)`, `Int32(_:)` toward zero, and so on. Strings are UTF-8 bytes: length is
`utf8.count`, index sign-extends with `Int8(bitPattern:)` (C's signed char), slice decodes the byte range, concat is
`+`, equality and order `==` and `<`. Arrays are `SpiralArray<T>`, created with `Array(repeating:count:)`, with
unchecked index and update (`Int` index, `Int32` length). Stack unions are a protocol plus one struct per case
(labels `f0`, `f1`, ...), matched on `tag` and cast with `as!`; heap and mutable layouts are classes
(closure fields take an `@escaping` initializer); closures are inner closures; tuple returns are Swift tuples read with
`.0`, `.1`. Join points are functions whose parameters have no external label (`_ p0`), so calls stay positional;
self-tail calls are `while true` / `continue` with a dead `return` of zero; `!!!!While` is `while true` with `break`;
macros are emitted as text. `failwith` writes its message with `fputs` and exits 1. Proof: the Kotlin runs above, where
Swift agreed on all 246 rows in each. Since pack-1p arrays are a `SpiralArray<T>` reference class over `[T]`, so an
alias or a callee sees every write. Since pack-1q (2026-10-16): the program also imports `WinSDK` and runs `spiral_main`
on a `CreateThread` thread with a 1 GB reserved stack (`STACK_SIZE_PARAM_IS_A_RESERVATION`, nothing committed up front),
since freeing a deep recursive union recurses
(the native tier builds Swift rows 16 to an exe: `test.ps1` strips each program's main block and links the batch exe
with a 1 GB main-thread stack reservation, `-Xlinker /STACK:1073741824`, because without whole-module optimization every
frontend job of a chunk would load `WinSDK`, ~1.2 s each, doubling the batch build); a recursive union's zero may refer
to itself through a `UHn_Zero()` struct with tag -1, emitted only when needed; function-typed parameters, captures,
closure-literal parameters and function-type domains are `@escaping`; join points that return records flatten through
`ty_to_data`; f32/f64 math calls the C functions from `CRT` (`sqrtf`/`sqrt`, `powf`/`pow`, ...), exactly what the C
oracle calls; an array element of several values is a Swift tuple; a union unbox over several scrutinees switches on the
shared tag, or -1 when the tags differ. Not supported yet: a closure that calls itself, a function type other than a
plain arrow, a recursive layout, a stack layout, a ref layout, and `!!!!BackendSwitch` records without a `Swift` key.
Since 2026-10-18 `global` text is emitted once, after `import CRT` and `import WinSDK`, at the top of the file. The
native tier's batch wrapper puts each program inside `enum SpiralBatch<slot>` and lifts its `import` lines to the top of
that file; a global function becomes a `static func` of the enum. Since pack-1r: `Printf` is `fputs` of the
`printf_pieces` text to `stdout`, and a unit tail inside a self-tail loop returns. Since pack-1s, narrowing and
sign-changing integer conversions wrap like C's casts (`truncatingIfNeeded:`, `bitPattern:`) instead of trapping, and
i64/u64 convert to and from f32/f64. Since pack-1u, lib code reaches its Swift arms (the same functions as Kotlin;
`print` for console output, `rounded(...)` for rounding, `Int32(_:radix:)`/`Int64(_:)` for parsing).

The eBPF backend (`codegenEbpf`, `--backend Ebpf` / `.ebpf`, 2026-10-10) is a C profile. The native tier compiles it
with the Windows C compiler (`gcc -std=c11 -O2 -w -x c`, the same `cc` as the C oracle) and runs the exe; it does not
load the kernel profile into a kernel. Every program has a 64-slot array map
(`spiral_map_lookup`, `spiral_map_update`; a full map rejects new keys and still overwrites existing ones). Self-tail
calls and `!!!!While` are `for` loops capped at `SPIRAL_LOOP_CAP`, and a capped loop's dead return is the type's zero
(`0`, `0u`, `0.0f`, `false`, `(SpiralTuple0){0}`). Since pack 7 every program carries two profiles: on the host the cap
is 16777216 and `int main` returns main's i32; under `__bpf__` (`clang -target bpf`) the cap is 8192, a value-returning
tail function calls `SPIRAL_LOOP_CAPPED()` after its loop
(its base cases leave through `return`, so control only falls out when the cap is hit), and the entry is a
`SEC("socket")` program that stores main's result in the global `spiral_exit_code`, or -2147483647 when a loop was
capped, with a GPL `LICENSE` section. A sample gets an Ebpf row when `tests/matrix.psd1`'s `Ebpf` list names it
(C is its oracle): the Kotlin v1 set plus the `ebpf_*` samples, which cover map edge cases
(negative and `INT32_MIN` keys, a stored 0, a full map), toward-zero division and remainder, arithmetic and logical
shifts by runtime counts, unsigned wrap, f32 ordering and division, int/float casts, bool logic, `!!!!NEQ`
(emitted as `!=`), nested tuples flattened into one struct, and several self-tail methods in one program. Scalars are
`int8_t`, `uint8_t`, `int16_t`, `uint16_t`, `int32_t`, `uint32_t`, `int64_t`, `uint64_t`, `float` and `bool`
(sub-word since EBPF-C-PROFILE 2026-10-19; `samples/i64_scalar` already agreed on 64-bit); char shares `int32_t` and,
not being a `number`, only supports equality. Tuple returns are flattened structs (`SpiralTupleN`). `int main` returns
main's i32 and prints nothing. Proof: hopac-20261010-164510 and single-flight-20261010-164532 agree 47 with DISAGREE 0;
in the 3774-row ladder single-flight-20261011-204644 all 51 Ebpf rows agree. Not supported yet: f64, NaN and infinity,
strings, unions, arrays, closures, heap references, globals, failwith, recursion that is not a self-tail call, a kernel
verifier, and `!!!!BackendSwitch` records without an `Ebpf` key.

## Rules

- The compiler writes its output next to its source (`samples/<name>/main.c`, ...), replacing the previous
  one. There is exactly one copy of each output and it is committed: `git diff samples` after a run is
  the check that outputs changed. Never edit outputs by hand; a hopacsota run rewrites them with hopacsota's
  output, so restore them (`git restore samples`) or rerun single-flight before committing. One
  `scripts/test.ps1` run at a time (it holds a named mutex per cache dir; a dead run abandons it).
- `-Accept` only in single-flight mode, only after reviewing every changed row of the baseline. Re-accepting
  is the agent's call (don't ask the user): accept when there is no `REGRESSED`/`DISAGREE` and every other
  changed row is explained, and only if the `-Accept` run reproduces the preceding single-flight run row for
  row (same verdicts and residual hashes). The oracle lives in the cache, never in the tree.
- Other generated results never go into the tree (the oracle, scoreboards, receipts, snapshots); hand-written
  matrix tables live in `tests/matrix.psd1`. `|core-` resolves to The-Spiral-Language's core in
  the fork that `scripts/init.ps1` clones to the repo's `deps/The-Spiral-Language` (`Get-SpiralPackageDir`, or
  `SPIRAL_COMPILER_PACKAGE_DIR`); do not copy it here.
- Keep both builds (single-flight and hopacsota) building against the same host.
- This directory holds sources, fixtures and docs only. Build output, toolchains, native binaries, run logs
  and the flat dependency directory stay in the cache directory; `.gitignore` catches in-tree builds.
- The core is one file, `apps/compiler/spiral_compiler.fs`, split into sections at its `/// ## Name` headers,
  one per upstream module. The hopacsota layer is its only conditional code: `#if SPIRAL_CORE_HOPACSOTA` blocks
  (markers at column 0) checked by `scripts/hopacsota-lint.ps1`; `Get-SpiralCoreProjection` (scripts/env.ps1)
  writes either build's view and `scripts/projection-hash.ps1` hashes both. Keep LF line endings (never
  `WriteAllLines`). Never put `#if` inside a section that maps to an upstream file: the upstream sync replaces
  those sections wholesale (README, "Upstream").
- Verify a core change with both builds (`build.ps1 -Mode single-flight` and `-Mode hopacsota`) and with
  single-flight's tests.

## Promotion criterion

hopacsota replaces single-flight as the default when `-Suite all` shows no `missing` rows, all native
columns agree, every row returns (`ok`, not `emitted`), `apps/spiral` compiles, and Check 2 determinism holds
(HOPACSOTA-P6, `hopacsota/PLAN.md`). Until then single-flight stays the oracle and the build that ships.
The status notes below are gpt5parallel's, which met the suite criterion on 2026-10-01 but stayed 4-5x slower
than single-flight on the mega roots; it was retired on 2026-10-31.

Status 2026-10-01 20:19 (`runs/hopac-20261001-194016`): **met** for the first time: no `missing` row, native
columns agree (`DISAGREE` 0), no row is `emitted`, `apps/spiral` compiles (359 s). One margin is thin: the 4
`frontier_runaway_inline_recursion` rows reach their `EJP0040` report in 14.5-16.5 s under suite load, against
the 17 s core deadline (FRONTIER.md fix 58). Before switching the default, repeat the suite a few times.

Status 2026-10-02 16:10 (`runs/hopac-20261002-153006`): still met, and the margin held in two more runs (11.3-11.7 s,
then 8.7-10.0 s; 15.2-15.9 s in a third on a throttled CPU, so it still depends on machine load); full parity, 33 more
rows byte-identical to single-flight (union arms ordered by case name, not
intern order). gpt5parallel remains 4-5x slower than single-flight on the mega roots (NEXT.md@47d1e562 item 1).

Status 2026-10-05 10:48 (`runs/hopac-20261005-101938`, `-Parallel 3`, ReadyToRun build with the term_core_impl split):
met;
1279 rows, no `missing`/`emitted`/timeout, DISAGREE 0, 12 rows `parity-residual-differs`
(format_any x4, native_float_nan_is x3,
ts_float_nan x4, rust_emit_tuple_args: BackendSwitch numbering). The slowest frontier rows now take 8-13 s under that
load against
the 17.9 s deadline (9-16 s before; frontier_hello ~2 s per fresh process instead of ~6-7 s), compile time summed over
the
suite 2,280 s vs 7,020 s the night before.

Status 2026-10-11 21:26
(`runs/hopac-20261011-195057`, `-Suite all -Native`, the gpt5parallel rung of the closure void-cast ladder):
suite dimensions met — 3774 rows (contracts 669, examples 3052, frontier 48, mega 5), no `missing`/`emitted`, DISAGREE
0,
baseline `missing|regressed` 0, native 2749 ran / 13 build-fail / oracle agree 2284, script exit 0; `apps/spiral` was
not
rebuilt in this run, so the full promotion criterion is not claimed. Measured against the single-flight rung around it
(`single-flight-20261011-190603` before, `single-flight-20261011-204644` restoring after), 84 of 3774 rows differ across
the
cores: 83 only in the emitted-text hash
(32 samples over 13 backends — portable_math_rounding 11, portable_console_lines 11,
portable_convert_parse 9), and 1 in compile status (`runaway_inline_match_recursion`, timeout before vs error under load
after,
non-ok in both); compile, native, exit and stdout are otherwise identical, and the restore reproduced its rung row for
row
(0 of 3774), so the emitted-output store is core-independent for this change. The gpt5parallel lane took 54.5 min
against single-flight's
34.8 and 39.4 min in the two flanking rungs.
