defmodule Spiral.Cells.LivebookTest do
  use ExUnit.Case, async: true
  import Kino.Test
  setup :configure_livebook_bridge

  test "the smart cell works inside the real Kino" do
    {kino, source} = start_smart_cell!(Spiral.Cells.SmartCell, %{"source" => "1i32", "timeout" => 10})
    assert source =~ "timeout: 10000"
    assert %{fields: %{"timeout" => 10, "print_code" => false}} = connect(kino, nil, 5_000)
    push_event(kino, "update_field", %{"field" => "timeout", "value" => "42"})
    assert_smart_cell_update(kino, %{"timeout" => 42}, "Spiral.Cells.eval!(" <> _, 5_000)
    assert Spiral.Cells.eval!("  \n") == Kino.nothing()
  end
end