defmodule Spiral.Cells.CompilerClient do
  alias Spiral.Cells.{CompilerDaemon, Domain}

  @spec compile(map(), keyword()) :: {:ok, String.t()} | {:error, term()}
  def compile(req, opts \\ []) do
    case Keyword.fetch(opts, :port) do
      {:ok, port} ->
        on_port(port, false, req)

      :error ->
        port = acquire_port()

        try do
          on_port(port, true, req)
        after
          release_port(port)
        end
    end
  end

  defp on_port(port, owned, req), do: Domain.client_compile(port, owned, stamp(), CompilerDaemon.served_dll_tag(), request_fields(req), facts())

  defp stamp, do: Integer.to_string(CompilerDaemon.code_stamp())

  @doc """
  The compiler daemons answering on the first 16 ports from the base port, each with its OS pid, code stamp, idle
  minutes, queued compiles and whether it is retiring. A daemon too old to answer `status` reports nil for those.
  """
  @spec live_daemons() :: [map()]
  def live_daemons, do: Domain.live_status(base_port())

  @spec pool_stats() :: map() | nil
  def pool_stats, do: Domain.pool_summary(base_port(), length(pool_ports()))

  @spec pool_ports() :: [non_neg_integer()]
  def pool_ports do
    size =
      case Integer.parse(System.get_env("SPIRAL_CELLS_COMPILERS") || "1") do
        {n, ""} when n >= 1 -> n
        _ -> 1
      end

    Enum.map(0..(size - 1), &(base_port() + &1))
  end

  defp busy_table, do: Domain.tables_ensure(:spiral_cells_compiler_busy, [:set, write_concurrency: true])

  defp acquire_port do
    table = busy_table()

    port =
      Enum.min_by(pool_ports(), fn port ->
        case :ets.lookup(table, port) do
          [{^port, busy}] -> busy
          [] -> 0
        end
      end)

    :ets.update_counter(table, port, 1, {port, 0})
    port
  end

  defp release_port(port), do: :ets.update_counter(busy_table(), port, -1, {port, 1})

  @spec ensure() :: :ok | {:error, Spiral.Cells.ProcessError.t()}
  def ensure, do: ensure(base_port())

  @spec ensure(non_neg_integer()) :: :ok | {:error, Spiral.Cells.ProcessError.t()}
  def ensure(port), do: Domain.client_ensure(port, stamp(), CompilerDaemon.served_dll_tag(), facts())

  @doc """
  Launches the daemon on the base port when nothing listens there, without waiting for it: a notebook run whose steps
  were all recalled never needs a compiler, but the next run's thin client (`run_notebook.ps1`) wants a warm daemon.
  """
  @spec prestart() :: :ok
  def prestart do
    _ = Domain.client_prestart(base_port(), facts())
    :ok
  end

  @doc """
  Retires the compiler daemons on this client's ports, if they are up: each finishes the compiles already queued and
  exits (killed if it is still up after 10 s). The test suite calls this when it ends, so no test daemon outlives `mix test`.
  """
  @spec shutdown() :: :ok
  def shutdown do
    Enum.each(pool_ports(), &Domain.client_retire_up(&1, stamp(), CompilerDaemon.served_dll_tag(), facts()))
    :ok
  end

  @doc false
  def keep_previous(path), do: Domain.client_keep_previous(facts(), path)

  @doc false
  def compiled_ebins, do: Domain.client_ebins(facts())

  defp facts do
    lib =
      case :code.lib_dir(:spiral_cells) do
        path when is_list(path) -> to_string(path)
        _ -> ""
      end

    [Path.expand(Application.app_dir(:spiral_cells)), lib, Enum.join(System.argv(), " "), mix_env(), File.cwd!()]
  end

  defp request_fields(req) do
    [req.backend, req.spi, req.rs, timeout_field(req.timeout), req.mtime, System.pid(), Map.get(req, :pin), Map.get(req, :test)]
    |> Enum.map(&wire_field/1)
  end

  defp wire_field(value) when is_binary(value), do: value
  defp wire_field(value) when is_integer(value), do: Integer.to_string(value)
  defp wire_field(_value), do: ""

  defp timeout_field(:infinity), do: "-1"
  defp timeout_field(ms), do: Integer.to_string(ms)

  defp base_port do
    case System.get_env("SPIRAL_CELLS_COMPILER_PORT") do
      value when value in [nil, ""] -> build_slot_port()
      _ -> CompilerDaemon.port()
    end
  end

  defp build_slot_port do
    first = CompilerDaemon.port()
    mine = CompilerDaemon.served_dll_tag()
    key = {__MODULE__, :slot_port, first, mine}

    case :persistent_term.get(key, nil) do
      nil ->
        port = Domain.pick_slot(first, mine)
        :persistent_term.put(key, port)
        _ = File.write(warm_port_file(Path.expand("../../..", __DIR__), CompilerDaemon.served_compiler_tag()), Integer.to_string(port))
        port

      port ->
        port
    end
  end

  @doc false
  def root_key(root) do
    root |> Domain.root_spelling() |> then(&:crypto.hash(:sha256, &1)) |> Base.encode16() |> binary_part(0, 16)
  end

  @doc false
  def warm_port_file(root, dll_tag), do: Path.join(Domain.client_runtime_dir(facts()), Domain.warm_port_name(root_key(root), dll_tag))

  defp mix_env do
    if Code.ensure_loaded?(Mix) and List.keymember?(Application.started_applications(), :mix, 0),
      do: Mix.env() |> Atom.to_string(),
      else: "dev"
  end
end
