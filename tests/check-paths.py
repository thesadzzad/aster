#!/usr/bin/env python3
"""Check that file paths mentioned in the vault actually exist.

The planning documents name concrete files — the crates, the source files,
the scripts. Those names are a contract with whoever writes the code, so a
typo in one of them should fail the build rather than surprise someone later.

Only paths that look like repository paths are checked:
  - the token starts with one of the known top-level directories
  - and it looks like a path, not prose

Paths that are planned but not written yet live in tests/planned-paths.txt.
Anything that is neither present nor listed there is a typo, and fails.

Exits non-zero and prints every missing path.
"""

import re
import sys
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parent.parent

TOP_LEVEL = (
    "crates",
    "tools",
    "packages",
    "system",
    "installation",
    "tests",
    "docs",
    ".github",
)

PATHLIKE = re.compile(
    r"(?<![\w/.-])"
    r"((?:"
    + "|".join(re.escape(d) for d in TOP_LEVEL)
    + r")(?:/[\w.@-]+)+)"
)

# A path may contain spaces: "docs/05-Decisions/ADR-0002 Compositor on Smithay.md".
# The regex above stops at the space, so we extend the match by hand.
SPACED = re.compile(r"^(?:[^\s].*?)\.(?:md|toml|rs|sh|py|yml|conf|txt|service|desktop)$")


def extend_with_spaces(match: re.Match, line: str) -> str:
    """Extend a path match across spaces when it ends in a known file extension."""
    candidate = match.group(1)
    rest = line[match.end():]
    # Stop at a backtick: a path inside a code span ends there.
    extra = re.match(
        r"^[^`\n]*?\.(?:md|toml|rs|sh|py|yml|conf|txt|service|desktop)", rest
    )
    if extra:
        candidate += extra.group(0)
    return candidate


def normalise(path: str) -> str:
    """Clean a matched path so it can be tested against the filesystem.

    - percent-decoding, so "docs/Start%20Here.md" finds "docs/Start Here.md"
    - dropping a trailing backtick or bracket, so a path inside a code span
      or a link target is not mistaken for prose
    """
    path = unquote(path)
    path = path.rstrip("`'),.;:")
    return path

FENCE = re.compile(r"^\s*```")


def strip_code(text: str) -> str:
    out = []
    in_fence = False
    for line in text.splitlines():
        if FENCE.match(line):
            in_fence = not in_fence
            out.append("")
            continue
        out.append("" if in_fence else line)
    return "\n".join(out)


def planned_paths() -> set[str]:
    manifest = Path(__file__).resolve().parent / "planned-paths.txt"
    if not manifest.exists():
        return set()
    entries = set()
    for line in manifest.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            entries.add(line)
    return entries


def main() -> int:
    files = [
        p
        for p in ROOT.rglob("*.md")
        if ".git" not in p.parts
        and ".obsidian" not in p.parts
        and ".prowl" not in p.parts
    ]

    planned = planned_paths()
    missing: list[tuple[Path, int, str]] = []
    checked = 0

    for path in files:
        text = strip_code(path.read_text(encoding="utf-8"))
        for lineno, line in enumerate(text.splitlines(), start=1):
            for match in PATHLIKE.finditer(line):
                rel = normalise(extend_with_spaces(match, line)).rstrip("/")
                checked += 1
                if (ROOT / rel).exists():
                    continue
                if rel in planned:
                    continue
                missing.append((path, lineno, rel))

    print(f"checked {checked} path reference(s) across {len(files)} files")
    print(f"{len(planned)} path(s) declared as planned but not yet written")

    if missing:
        print(f"\n{len(missing)} missing path(s):\n")
        for path, lineno, rel in missing:
            print(f"  {path.relative_to(ROOT)}:{lineno} -> {rel}")
            print("      add it to tests/planned-paths.txt if it is planned")
        return 1

    print("all referenced paths exist")
    return 0


if __name__ == "__main__":
    sys.exit(main())
