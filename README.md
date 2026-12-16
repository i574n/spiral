# spiral

<https://i574n.github.io/spiral>

[![깃허브 코드스페이스](https://github.com/codespaces/badge.svg)](https://github.com/codespaces/new?hide_repo_select=true&ref=main&repo=812485896)

Spiral is a statically typed functional language with staged compilation: a partial evaluator runs the
program at compile time and emits only what stays dynamic. Whatever can be known before the program runs is
burned away at compile time; only what must stay alive reaches the output. This repository holds the compiler,
the standard library and the applications built on them.

## Layout

| Path | What it is |
| --- | --- |
| `apps/compiler` | The compiler. `spiral_compiler.fs` is the F# compiler; the `.spi` modules beside it (listed in `package.spiproj`) are the compiler being rewritten in Spiral itself. `samples/` (533 programs) and `tests/` are its test corpus; `scripts/` builds and tests it. |
| `lib/spiral` | The standard library (165 `.spi` modules). |
| `apps/spiral` | The `spiral` command line program (Spiral source in `spiral.spi`, generated Rust in `spiral.rs`). |
| `apps/spiral-launcher` | Starts the installed compiler: finds the compiler DLL and `dotnet` and runs the program it is asked for. |
| `apps/wasm` | The command line program's commands built for WebAssembly (`spiral_wasm`). |
| `apps/packages` | A package tool: reads TOML manifests, resolves and writes lock files, with a dry-run mode. |
| `apps/kernel` | A Lean kernel in Spiral: reads Lean's export format (one JSON row per line) and works with its terms (`inductive.spi`, `conversion.spi`, `bignat.spi`, `lean.spi`). |
| `apps/realworld` | A [RealWorld](https://github.com/gothinkster/realworld) (Conduit) API server: routes, auth and model. |
| `apps/lisp` | A small Lisp: reader, macro expansion, scopes and an evaluator. |
| `apps/transformer` | A transformer model read from binary weights, with a training step and an oracle to check it. |
| `apps/plot` | Charts, with generated HTML, notebook and Livebook outputs beside the source. |
| `apps/near_wallet` | A NEAR wallet web app (Rust, Gleam and HTML). |
| `apps/bench_parsing` | A parsing benchmark that compares parser styles. |
| `apps/zed` | Spiral language support for the [Zed](https://zed.dev) editor. |
| `infra/k3s-compiler` | A container image and a k3s deployment for the compiler. |
| `scripts` | Repository-wide build, test and publish scripts. |

## Backends

One Spiral program compiles to any of these targets: F#, C, C++ (with CUDA), Rust, Zig, Pascal, TypeScript,
Python (with CUDA), Lua, Gleam, WebAssembly, WGSL, Lean, Bend, Kotlin, Swift, Calyx, OpenQASM and eBPF.
`apps/compiler/scripts/trial.ps1 <sample> -Backend <name>` compiles one sample to one of them.

## Building

The scripts are PowerShell 7 (`pwsh`). The Rust toolchain is pinned in `rust-toolchain.toml`; `flake.nix`
provides a Nix development shell.

```powershell
git clone https://github.com/i574n/spiral.git
cd spiral
pwsh scripts/workflow.ps1
```

`scripts/workflow.ps1` initializes the repository, installs the .NET SDK the compiler needs
(`apps/compiler/scripts/install-dotnet.ps1`), builds the compiler, runs the formatter report and the test
suite, regenerates the file tree pages, builds the `spiral` program and publishes. With `-K3s` it also runs a
smoke test of the compiler in a throwaway k3s namespace (Linux only).

To work on the compiler alone:

```powershell
pwsh apps/compiler/scripts/build.ps1 -Mode single-flight
pwsh apps/compiler/scripts/test.ps1 -Mode single-flight -Suite all
```

## Links

- Repository file tree (HTML): <https://i574n.github.io/spiral>
- The `spiral` command line program: <https://i574n.github.io/spiral/apps/spiral/spiral.spi.html>
- Parsing library: <https://i574n.github.io/spiral/lib/spiral/parsing.spi.html>
- Spiral ChatGPT pitch conversation (en-US): <https://chat.openai.com/share/62ae3405-4d5f-4cff-a7d9-10ed67cc7cf2>
- Spiral ChatGPT pitch conversation (pt-BR): <https://chat.openai.com/share/1ad5a1de-ca7a-4d26-8594-f1901c56281c>
- Forum post (pt-BR), "Pitch: A linguagem de programação Spiral":
  <https://www.tabnews.com.br/i574n/pitch-a-linguagem-de-programacao-spiral-chatgpt>

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](https://github.com/i574n/.github/blob/main/CONTRIBUTING.md).

## License

This project is licensed under the AGPLv3 License. See the [LICENSE](https://github.com/i574n/spiral/blob/main/LICENSE)
file for details.

`apps/compiler/spiral_compiler.fs` derives from [The Spiral Language](https://github.com/mrakgr/The-Spiral-Language) and
is also available under its Mozilla Public License 2.0 (see `deps/The-Spiral-Language/LICENSE`).
