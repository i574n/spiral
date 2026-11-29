defmodule Spiral.Cells.Livebook do
  use Application

  @impl true
  def start(_type, _args) do
    Kino.SmartCell.register(Spiral.Cells.SmartCell)
    Application.put_env(:spiral_cells, :renderer, __MODULE__)
    Supervisor.start_link([], strategy: :one_for_one, name: __MODULE__.Supervisor)
  end

  def nothing, do: Kino.nothing()
  def value(text), do: Kino.Text.new(text, terminal: true)
  def display(output), do: Kino.render(display_kino(output))

  def display_kino(%{mime: "text/html", data: data}), do: Kino.HTML.new(data)
  def display_kino(%{mime: "image/" <> _ = mime, data: data}), do: Kino.Image.new(data, mime)
  def display_kino(%{data: data}), do: Kino.Text.new(data)
end
