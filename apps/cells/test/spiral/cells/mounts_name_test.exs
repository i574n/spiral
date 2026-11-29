defmodule Spiral.Cells.MountsNameTest do
  use ExUnit.Case, async: true


  test "a hyphenated package directory mounts under a name the package syntax reads as one package" do
    assert Spiral.Cells.Domain.mounts_name("C:/work/tibia/target/zig-oracle-c") == "zig_oracle_c"
    assert Spiral.Cells.Domain.mounts_name("/repo/lab/dota-lua-bindings") == "dota_lua_bindings"
  end

  test "an uppercase backlog-id lab directory mounts under a lowercase name" do
    assert Spiral.Cells.Domain.mounts_name("C:/work/spiral/lab/KINO-WITHOUT-ELIXIR") == "kino_without_elixir"
  end

  test "valid names stay as they are and a leading digit gets a prefix" do
    assert Spiral.Cells.Domain.mounts_name("/repo/src") == "src"
    assert Spiral.Cells.Domain.mounts_name("/repo/lab/2d.grid") == "_2d_grid"
  end
end
