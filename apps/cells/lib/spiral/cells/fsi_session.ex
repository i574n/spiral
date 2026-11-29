defmodule Spiral.Cells.FsiSession do
  @moduledoc """
  One long-lived `dotnet fsi` per notebook, run by the typed Spiral actor `fsi_actor.spi`: each F# cell is one
  `;;`-terminated submission, its output cut at a sentinel, its value shown, its budget enforced by killing the
  process tree. This module only resolves the toolchain and the environment and submits the prelude.
  """

  alias Spiral.Cells.Domain

  @startup_timeout 300_000
  @fsi_args ["fsi", "--nologo", "--quiet", "--utf8output", "--readline-", "--langversion:preview"]

  @type outcome ::
          {:ok, %{output: String.t(), value: String.t() | nil}}
          | {:error, %{output: String.t(), reason: :failed | :timeout | :closed}}

  @spec start(keyword()) :: {:ok, term()} | {:error, String.t()}
  def start(opts \\ []) do
    dotnet = opts[:dotnet] || Domain.tool("dotnet", opts)

    if is_binary(dotnet) and (File.regular?(dotnet) or System.find_executable(dotnet) != nil) do
      env = [{"DOTNET_NOLOGO", "1"}, {"DOTNET_CLI_TELEMETRY_OPTOUT", "1"} | opts[:env] || []]
      {exe, args, env} = utf8_stdin(resolve(dotnet), @fsi_args, env)
      token = Integer.to_string(:erlang.unique_integer([:positive])) <> Integer.to_string(System.os_time(:microsecond), 36)

      case Domain.fsi_start(exe, args, env, opts[:cd], token) do
        {:ok, session} ->
          case submit(session, prelude_text(opts), timeout: opts[:startup_timeout] || @startup_timeout, label: "prelude") do
            {:ok, _} ->
              {:ok, session}

            {:error, %{output: output, reason: reason}} ->
              stop(session)
              {:error, "the F# session did not start (#{reason})\n#{output}"}
          end

        failed ->
          failed
      end
    else
      {:error, "`dotnet fsi` was not found"}
    end
  end

  @spec submit(term(), String.t(), keyword()) :: outcome()
  def submit(session, code, opts \\ []) when is_binary(code),
    do: Domain.fsi_submit(session, code, Keyword.get(opts, :label, "input.fsx"), Keyword.get(opts, :timeout, 300_000))

  @spec stop(term()) :: :ok
  def stop(session), do: Domain.fsi_stop(session)

  @spec alive?(term()) :: boolean()
  def alive?(session), do: Domain.fsi_alive(session)

  @spec os_pid(term()) :: non_neg_integer()
  def os_pid(session), do: Domain.fsi_os_pid(session)

  @doc false
  def formatting_dll(opts) do
    case Keyword.get(opts, :formatting_dll) do
      false -> nil
      path when is_binary(path) -> path
      nil -> System.get_env("SPIRAL_CELLS_FORMATTING_DLL") || :nuget
    end
  end

  defp prelude_text(opts) do
    case formatting_dll(opts) do
      nil -> Domain.fsi_prelude("shim", "", "")
      :nuget -> Domain.fsi_prelude("nuget", "", "")
      dll ->
        html = Path.join(Path.dirname(dll), "Microsoft.AspNetCore.Html.Abstractions.dll")
        Domain.fsi_prelude("dll", dll, if(File.regular?(html), do: html, else: ""))
    end
  end

  defp resolve(exe), do: if(File.regular?(exe), do: exe, else: System.find_executable(exe))

  @doc false
  def utf8_stdin(dotnet, fsi_args, env) do
    case :os.type() do
      {:win32, _} ->
        path = Path.dirname(dotnet) <> ";" <> (System.get_env("PATH") || "")
        command = Enum.join(["chcp 65001 >nul && " <> Path.rootname(Path.basename(dotnet)) | fsi_args], " ")
        {System.find_executable("cmd.exe") || "cmd.exe", ["/d", "/s", "/c", command], List.keystore(env, "PATH", 0, {"PATH", path})}

      _ ->
        {dotnet, fsi_args, env}
    end
  end
end
