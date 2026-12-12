# Recursive union with three cases

`int_tree` is a recursive union with three cases (`Leaf`, `Marker`, `Node`). `main` builds a tree that shares one
branch twice and passes it to `sum`, a separately declared recursive function, so the recursive value crosses a
function parameter boundary. The tree sums to 5 and `main` returns `sum tree -. 5i32`, so a correct build exits 0.

The sample compiles to every backend whose output sits beside `main.spi` (Bend, C, F#, Gleam, Kotlin, Lean, Lua,
Pascal, Python, Rust, Swift, TypeScript, WebAssembly, Zig). `tests/matrix.psd1` keeps it because its test block covers
every Cells backend; the Swift, Bend and Kotlin rows have no Cells target.

This case used to fail before portable lowering (status 5, `FatalError`, no output) once the recursive
value crossed the function parameter; it was kept as a frontier fixture for that.
