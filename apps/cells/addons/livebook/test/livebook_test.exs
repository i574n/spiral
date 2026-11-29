defmodule Spiral.Cells.LivebookTest do
  use ExUnit.Case, async: true

  test "the add-on installs itself as the Cells renderer" do
    assert Application.get_env(:spiral_cells, :renderer) == Spiral.Cells.Livebook
  end

  test "empty code renders as nothing in Livebook" do
    assert Spiral.Cells.eval!("   \n") == Kino.nothing()
  end

  test "a value renders as terminal text" do
    assert %{type: :terminal_text, text: "49"} = Kino.Render.to_livebook(Spiral.Cells.Livebook.value("49"))
  end

  test "displays render as Cells outputs" do
    assert %Kino.Image{mime_type: "image/svg+xml"} =
             Spiral.Cells.Livebook.display_kino(%{mime: "image/svg+xml", data: "<svg/>"})

    assert %Kino.JS{module: Kino.HTML} = Spiral.Cells.Livebook.display_kino(%{mime: "text/html", data: "<b>x</b>"})
  end
end
