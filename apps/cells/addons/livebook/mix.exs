defmodule Spiral.Cells.Livebook.MixProject do
  use Mix.Project

  def project do
    [
      app: :spiral_cells_livebook,
      version: "0.1.0",
      elixir: "~> 1.18",
      deps: [{:kino, "~> 0.19.1"}, {:spiral_cells, path: "../.."}],
      description: "Livebook smart cell and Kino rendering for Spiral Cells"
    ]
  end

  def application, do: [mod: {Spiral.Cells.Livebook, []}, extra_applications: [:logger]]
end
