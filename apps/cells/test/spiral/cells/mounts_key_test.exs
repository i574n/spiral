defmodule Spiral.Cells.MountsKeyTest do
  use ExUnit.Case, async: true

  setup do
    package = Spiral.Cells.TestHelpers.tmp_dir!("keyed_mount")
    manifest = Path.join(package, "package.spiproj")
    File.write!(manifest, "packageDir: ../somewhere\nmodules:\n    trial\n")
    File.write!(Path.join(package, "trial.spi"), "inl answer () = 1i32\n")
    %{entries: [%{name: "trial", kind: :shadow, target: package}], package: package, manifest: manifest}
  end

  test "an unchanged package reuses its mount", %{entries: entries} do
    assert {:ok, first} = Spiral.Cells.Domain.mounts_ensure(entries)
    assert {:ok, ^first} = Spiral.Cells.Domain.mounts_ensure(entries)
  end

  test "a source edit gets a new mount even when the manifest keeps its mtime", %{entries: entries, package: package, manifest: manifest} do
    {:ok, %{mtime: kept}} = File.stat(manifest, time: :posix)
    assert {:ok, before} = Spiral.Cells.Domain.mounts_ensure(entries)
    File.write!(Path.join(package, "trial.spi"), "inl answer () = 22i32\n")
    File.touch!(manifest, kept)
    assert {:ok, after_edit} = Spiral.Cells.Domain.mounts_ensure(entries)
    refute before == after_edit
  end

  test "a new sibling module gets a new mount even when the manifest keeps its mtime", %{entries: entries, package: package, manifest: manifest} do
    {:ok, %{mtime: kept}} = File.stat(manifest, time: :posix)
    assert {:ok, before} = Spiral.Cells.Domain.mounts_ensure(entries)
    File.write!(Path.join(package, "terms.spi"), "inl term () = 2i32\n")
    File.touch!(manifest, kept)
    assert {:ok, after_add} = Spiral.Cells.Domain.mounts_ensure(entries)
    refute before == after_add
    assert File.exists?(Path.join([after_add, "trial", "terms.spi"]))
  end
end
