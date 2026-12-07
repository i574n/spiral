# Samples

One directory per fixture, each with `package.spiproj` and `main.spi` (top-down) or `main.spir`
(bottom-up). `scripts/test.ps1` discovers them by name:

| Pattern | Suite | Goldens |
|---|---|---|
| `frontier_<name>` | frontier | the smallest programs the Hopac core must finish first |
| `<name>` | examples | backend fixtures: `main.fsx`, `main.c`, `main.rs`, `main.pas` beside the source |
| `contract_<name>` | contracts | type-system contract cases, compiled to F# (negative cases must be rejected) |
| `mega_<name>` | mega (root), contracts (sub-packages) | the five megaprojects; `tests/matrix.psd1` (`Mega`) lists their roots |

`core/` is the small portable `core-` package the fixtures share (`packages: core-`); the full standard
library (`packages: |core-`) is The-Spiral-Language's core, reached through the repo's
`deps/The-Spiral-Language` clone. Expected results live in the cache (`baseline/EXPECTED.tsv`).
C shims for native builds: `../tests/native-shims/`; per-fixture C flags: `../tests/matrix.psd1` (`CFlags`). Never
compile in place: the
compiler writes residuals beside its input, so the matrix stages a copy in the cache.

## Spiral and Rust side by side

Six samples, each with the best attempt at the same thing in Rust and the compiler's answer. The samples named
`showcase_...` check that answer in their own tests. The other three keep the attempt beside them, and the answer
in the table is the one rustc gave in November 2026.

| Sample | What it shows | What Rust answers |
|---|---|---|
| `showcase_gadt_rules` | rules are typed data, and the rules for each type are evaluated while compiling | E0308, mismatched types |
| `hidden_stages` | policies with different internal state behind one type | E0191, the state type must be named |
| `showcase_hkt_one_rule` | one rule runs as a check, a simulation and an audit | E0109, a type parameter can't take one |
| `decimal_scales` | the number of decimals is part of the type, so a price can't be rounded by accident | type parameters can't be used in const operations |
| `reflection_diffs` | what changed between two records, found by reading the record's own fields | E0599, no field list without a macro crate |
| `showcase_fiscal_kernel` | one source becomes C, Rust, F#, TypeScript, Pascal and Python | E0308, the Rust version can't refine the type |

Where Rust does better:

- `showcase_hkt_one_rule` can be written in Rust with a generic associated type and a marker type for each effect.
  It compiles and gives the same result, at the cost of one extra type per effect.
- Rust refuses to use a value after it has been moved (E0382), so a door that was closed can't be closed again.
  Spiral has no such check.
