defmodule Spiral.Cells.CompilerPool do
  alias Spiral.Cells.CompilerDaemon
  alias Spiral.Cells.Domain

  @default_server_mb 1_000
  @default_reserve_mb 1_500

  @type option ::
          {:first, pid()}
          | {:max_workers, pos_integer()}
          | {:fair, boolean()}
          | {:start_worker, (-> {:ok, pid()} | {:error, term()})}
          | {:free_mb, (-> non_neg_integer() | nil)}

  @spec start_link([option()]) :: {:ok, term()}
  def start_link(opts) do
    start = Keyword.get(opts, :start_worker)
    starter = if is_function(start, 0), do: fn -> started(start) end, else: nil
    free = Keyword.get(opts, :free_mb, &free_mb/0)
    needed = Domain.count_or(System.get_env("SPIRAL_CELLS_DAEMON_SERVER_MB") || "", @default_server_mb) + Domain.count_or(System.get_env("SPIRAL_CELLS_DAEMON_RESERVE_MB") || "", @default_reserve_mb)
    {:ok, Domain.pool_start(Keyword.fetch!(opts, :first), Keyword.get(opts, :max_workers, 1), Keyword.get(opts, :fair, true), needed, &run/2, starter, fn -> gauged(free) end)}
  end

  @spec compile(term(), String.t(), map()) :: term()
  def compile(pool, client, req), do: Domain.pool_compile(pool, client, req)

  @spec stats(term()) :: map()
  def stats(pool), do: Domain.pool_stats(pool)

  @spec settings(String.t() | nil) :: %{max_workers: pos_integer(), fair: boolean(), fair_single: boolean()}
  def settings(pool) do
    workers = Domain.pool_max_workers(pool || "")
    fair = System.get_env("SPIRAL_CELLS_DAEMON_FAIR") != "0"
    %{max_workers: workers, fair: fair, fair_single: workers == 1 and pool not in [nil, "off", "0"] and fair}
  end

  defp run(worker, req) do
    GenServer.call(worker, {:compile, req}, :infinity)
  catch
    :exit, reason -> {:error, "compiler worker failed: #{inspect(reason)}"}
  end

  defp started(start) do
    case start.() do
      {:ok, pid} ->
        pid

      {:error, reason} ->
        IO.puts("compiler pool could not start a worker: #{inspect(reason)}")
        nil
    end
  end

  defp gauged(free) do
    case free.() do
      mb when is_integer(mb) -> mb
      _ -> nil
    end
  rescue
    _ -> nil
  catch
    _, _ -> nil
  end

  @doc false
  def free_mb do
    case :os.type() do
      {:win32, _} ->
        case System.cmd("pwsh", ["-NoProfile", "-NonInteractive", "-Command", "(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory"], stderr_to_stdout: true) do
          {text, 0} ->
            case Integer.parse(String.trim(text)) do
              {kb, _} -> div(kb, 1024)
              _ -> nil
            end

          _ ->
            nil
        end

      _ ->
        case File.read("/proc/meminfo") do
          {:ok, text} ->
            case Domain.mem_available_mb(text) do
              -1 -> nil
              mb -> mb
            end

          _ ->
            nil
        end
    end
  rescue
    _ -> nil
  end

  @doc false
  def worker_starter(toolchain, limits) do
    fn -> CompilerDaemon.start_link([port: 0, worker: true, limits: limits] ++ toolchain) end
  end
end
