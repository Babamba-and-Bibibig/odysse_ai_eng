#!/usr/bin/env python3
"""Link local SKILL.md packages into Codex's standard repository skill directory."""

from pathlib import Path
import os
import sys


def link_skills(root: Path) -> tuple[list[str], list[str]]:
    root = root.resolve()
    directory = root / ".agents" / "skills"
    for parent in (directory.parent, directory):
        if (parent.exists() or parent.is_symlink()) and not parent.is_dir():
            raise ValueError(f"Kept existing non-directory: {parent}")
    packages = sorted(path for path in (root / "skills").iterdir()
                      if path.is_dir() and (path / "SKILL.md").is_file())
    directory.mkdir(parents=True, exist_ok=True)
    linked, conflicts = [], []
    for package in packages:
        destination = directory / package.name
        if os.path.lexists(destination):
            if destination.resolve() != package.resolve():
                conflicts.append(package.name)
            continue
        destination.symlink_to(os.path.relpath(package, directory.resolve()), target_is_directory=True)
        linked.append(package.name)
    return linked, conflicts


def main() -> int:
    try:
        linked, conflicts = link_skills(Path(__file__).resolve().parent.parent)
    except (OSError, ValueError) as error:
        print(f"Skill linking stopped: {error}", file=sys.stderr)
        return 1
    print(f"Codex skill links added: {len(linked)}. Existing entries and MCP settings preserved.")
    for name in conflicts:
        print(f"Kept existing .agents/skills/{name}; rename the local skill folder to link both.",
              file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
