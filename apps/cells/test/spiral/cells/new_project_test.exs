defmodule Spiral.Cells.NewProjectTest do
  use ExUnit.Case, async: true

  test "a new project gets the dotfiles, the package and a starter module named after it" do
    dir = Path.join(Spiral.Cells.TestHelpers.tmp_dir!("new_project"), "ledger")

    assert {:ok, files} = Spiral.Cells.Domain.new_project_create(dir, "ledger")
    assert files == [".editorconfig", ".gitattributes", ".gitignore", "scripts/cells.spi", "scripts/package.spiproj", "src/ledger.spi", "src/package.spiproj"]
    assert File.read!(Path.join(dir, "scripts/cells.spi")) =~ "spiral.notebook"
    assert File.read!(Path.join(dir, "scripts/cells.spi")) =~ "--trial"
    assert File.read!(Path.join(dir, "scripts/package.spiproj")) == "packages:\n    |core-\n    spiral-\nmodules:\n    cells\n"
    assert File.read!(Path.join(dir, "src/package.spiproj")) == "packages: |core-\nmodules:\n    ledger\n"
    assert File.read!(Path.join(dir, "src/ledger.spi")) =~ "test ledger static ="
    refute File.read!(Path.join(dir, "src/ledger.spi")) =~ "PROJECT_NAME"
    assert Spiral.Cells.Domain.new_project_epic("ledger_v2") =~ "kit agile add <backlog root> LEDGER-V2 Epic P2 D5"
  end

  test "a directory that already holds files is refused, and so is a name that is not a module name" do
    dir = Spiral.Cells.TestHelpers.tmp_dir!("new_project_busy")
    File.write!(Path.join(dir, "keep.txt"), "x")

    assert {:error, {:not_empty, ^dir}} = Spiral.Cells.Domain.new_project_create(dir, "busy")
    assert {:error, {:invalid_name, "Ledger"}} = Spiral.Cells.Domain.new_project_create(Path.join(dir, "fresh"), "Ledger")
    file = Path.join(dir, "keep.txt")
    assert {:error, {:is_file, ^file}} = Spiral.Cells.Domain.new_project_create(file, "busy")
    assert File.ls!(dir) == ["keep.txt"]
  end
end
