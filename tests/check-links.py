#!/usr/bin/env python3
"""Check that every link in the vault resolves.

Two kinds of link are checked:

  - Markdown links:  [text](path.md)
  - Wikilinks:       [[Note]]  (still supported, in case any are added later)

For markdown links the path is resolved relative to the file that contains
it, exactly as GitHub and Obsidian both do.

A link is broken if the target does not exist. A link into a directory is
fine — those are the folder index links.

Exits non-zero and prints every broken link.
"""

import re
import sys
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"

MD_LINK = re.compile(r"\[([^\]]*)\]\(([^)\s]+?)\)")
WIKILINK = re.compile(r"\[\[([^\]\|]+?)(?:\|[^\]]*?)?\]\]")
FENCE = re.compile(r"^\s*```")


def markdown_files() -> list[Path]:
    return [
        p
        for p in ROOT.rglob("*.md")
        if ".git" not in p.parts
        and ".obsidian" not in p.parts
        and ".prowl" not in p.parts
    ]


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


def is_external(url: str) -> bool:
    return url.startswith(("http://", "https://", "mailto:", "#", "//"))


def main() -> int:
    files = markdown_files()
    if not files:
        print("no markdown files found", file=sys.stderr)
        return 1

    stems: dict[str, list[Path]] = {}
    for path in files:
        stems.setdefault(path.stem, []).append(path)

    broken: list[tuple[Path, int, str]] = []
    checked = 0

    for path in files:
        text = strip_code(path.read_text(encoding="utf-8"))
        for lineno, line in enumerate(text.splitlines(), start=1):
            # Markdown links.
            for match in MD_LINK.finditer(line):
                url = match.group(2).strip()
                if not url or is_external(url):
                    continue
                # A link may carry a title or an anchor.
                target = unquote(url.split("#", 1)[0].split("?", 1)[0])
                if not target:
                    continue
                checked += 1
                resolved = (path.parent / target).resolve()
                if resolved.exists():
                    continue
                # Fall back to matching by stem, the way Obsidian does.
                if Path(target).stem in stems:
                    continue
                broken.append((path, lineno, url))

            # Wikilinks.
            for match in WIKILINK.finditer(line):
                target = match.group(1).strip()
                if not target or target.startswith("#"):
                    continue
                target = target.split("#", 1)[0].split("^", 1)[0].strip()
                if not target:
                    continue
                checked += 1
                if Path(target).stem in stems:
                    continue
                if (ROOT / target).exists():
                    continue
                broken.append((path, lineno, f"[[{target}]]"))

    print(f"checked {checked} link(s) across {len(files)} files")

    if broken:
        print(f"\n{len(broken)} broken link(s):\n")
        for path, lineno, target in broken:
            print(f"  {path.relative_to(ROOT)}:{lineno} -> {target}")
        return 1

    print("all links resolve")
    return 0


if __name__ == "__main__":
    sys.exit(main())
