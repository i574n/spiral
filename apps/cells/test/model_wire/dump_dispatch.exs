out = System.get_env("MODEL_WIRE_OUT") || raise "set MODEL_WIRE_OUT"
File.mkdir_p!(out)
notebooks = String.split(System.get_env("MODEL_WIRE_NOTEBOOKS") || "spi/verdict_text.spi,spi/toolchain.spi", ",", trim: true)
Code.ensure_loaded!(Spiral.Cells)
Code.ensure_loaded!(Spiral.Cells.Domain)
1 = :erlang.trace_pattern({Spiral.Cells, :run, 2}, true, [])
1 = :erlang.trace_pattern({Spiral.Cells.Domain, :memo_key, 3}, [{:_, [], [{:return_trace}]}], [])
_ = :erlang.trace(:all, true, [:call, {:tracer, self()}])

for path <- notebooks do
  {status, _report} = Spiral.Cells.Notebook.run_report(Path.expand(path))
  IO.puts("#{path}: #{inspect(status) |> String.slice(0, 120)}")
end

:erlang.trace(:all, false, [:call])
:erlang.trace_pattern({Spiral.Cells, :run, 2}, false, [])
:erlang.trace_pattern({Spiral.Cells.Domain, :memo_key, 3}, false, [])

events =
  Stream.repeatedly(fn ->
    receive do
      {:trace, pid, :call, {Spiral.Cells, :run, [code, opts]}} -> {:run, pid, code, opts}
      {:trace, pid, :call, {Spiral.Cells.Domain, :memo_key, args}} -> {:key_call, pid, args}
      {:trace, pid, :return_from, {Spiral.Cells.Domain, :memo_key, 3}, key} -> {:key_return, pid, key}
    after
      2_000 -> nil
    end
  end)
  |> Enum.take_while(& &1)

safe = fn opts -> Enum.map(opts, fn {k, v} -> {k, if(is_function(v), do: :function, else: v)} end) end

runs = for {:run, _pid, code, opts} <- events, do: {code, safe.(opts)}

{keys, _open} =
  Enum.reduce(events, {[], %{}}, fn
    {:key_call, pid, args}, {acc, open} -> {acc, Map.put(open, pid, args)}
    {:key_return, pid, key}, {acc, open} -> {[{Map.get(open, pid), key} | acc], Map.delete(open, pid)}
    _, state -> state
  end)

runs
|> Enum.with_index()
|> Enum.each(fn {{code, opts}, i} ->
  File.write!(Path.join(out, "dispatch_#{i}.bin"), :erlang.term_to_binary({code, opts}))
  IO.puts("dispatch_#{i}: keys=#{opts |> Keyword.keys() |> Enum.join(",")} code_bytes=#{byte_size(code)}")
end)

keys
|> Enum.reverse()
|> Enum.with_index()
|> Enum.each(fn {{args, key}, i} ->
  File.write!(Path.join(out, "memo_key_#{i}.bin"), :erlang.term_to_binary({args, key}))
end)

IO.puts("dispatched #{length(runs)} calls, #{length(keys)} memo keys")
