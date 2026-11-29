out = System.get_env("MODEL_WIRE_OUT") || raise "set MODEL_WIRE_OUT"
File.mkdir_p!(out)
budget = 300_000

cases = [
  {"ok_rust_print", "///> rust\nconsole.write_line \"Hello from Spiral!\"\n", [timeout: budget]},
  {"ok_rust_value", "///> rust\n1i32", [timeout: budget]},
  {"ok_gleam_value", "///> gleam\n1i32 + 2i32", [timeout: budget]},
  {"spiral_error", "///> rust\n1i32 + \"a\"", [timeout: budget]},
  {"timeout", "///> rust\nconsole.write_line \"slow\"\n", [timeout: 1]},
  {"unknown_backend", "///> fortran\n1", [timeout: budget]}
]

for {name, code, opts} <- cases do
  reply =
    try do
      Spiral.Cells.run(code, opts)
    rescue
      e -> {:raised, Exception.message(e)}
    end

  bytes = :erlang.term_to_binary(reply)
  File.write!(Path.join(out, name <> ".bin"), bytes)
  IO.puts("#{name}: #{reply |> elem(0) |> inspect} #{byte_size(bytes)} bytes")
end
