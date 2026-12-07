defmodule Spiral.Cells do
  @compile {:no_warn_undefined, :spiral_livebook}
  def eval!(source, opts \\ []), do: :spiral_livebook.evaluated(source, opts)
end

for {name, fields} <- [
      SpiralError: [:message, :details, :result],
      TimeoutError: [:message, :timeout, :output],
      ProcessError: [:message, :exit_status, :output, :reason]
    ] do
  defmodule Module.concat(Spiral.Cells, name), do: defexception(fields)
end

defmodule Spiral.Cells.SmartCell do
  use Kino.JS, assets_path: "assets"
  use Kino.JS.Live
  use Kino.SmartCell, name: "Spiral"
  @compile {:no_warn_undefined, :spiral_livebook}

  @impl true
  def init(attrs, ctx) do
    attrs = JSON.decode!(:spiral_livebook.opened(JSON.encode!(attrs)))
    {:ok, assign(ctx, attrs: attrs), editor: [source: attrs["source"], language: "javascript", placement: :bottom]}
  end

  @impl true
  def handle_connect(ctx), do: {:ok, %{fields: fields(ctx.assigns.attrs)}, ctx}

  @impl true
  def handle_event("update_field", event, ctx) do
    attrs = JSON.decode!(:spiral_livebook.changed(JSON.encode!(ctx.assigns.attrs), JSON.encode!(event)))
    broadcast_event(ctx, "update", %{"fields" => fields(attrs)})
    {:noreply, assign(ctx, attrs: attrs)}
  end

  @impl true
  def handle_editor_change(source, ctx), do: {:ok, assign(ctx, attrs: Map.put(ctx.assigns.attrs, "source", source))}

  @impl true
  def to_attrs(ctx), do: ctx.assigns.attrs

  @impl true
  def to_source(attrs), do: :spiral_livebook.generated(JSON.encode!(attrs))

  defp fields(attrs), do: Map.delete(attrs, "source")
end

defmodule Spiral.Cells.Livebook do
  use Application
  @ebins for dir <- ["../build", "../../../build"], do: Path.expand(dir <> "/dev/erlang/*/ebin", __DIR__)

  @impl true
  def start(_type, _args) do
    Code.append_paths(Enum.flat_map(@ebins, &Path.wildcard/1))
    Kino.SmartCell.register(Spiral.Cells.SmartCell)
    Supervisor.start_link([], strategy: :one_for_one)
  end
end