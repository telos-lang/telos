#!/usr/bin/env python3
from __future__ import annotations

import pathlib
import re
import sys


EXPORT_RE = re.compile(r"^export\s+(?:native\s+)?(?:class|data|trait)\b")


def previous_nonblank(lines: list[str], index: int) -> int | None:
    cursor = index - 1
    while cursor >= 0 and not lines[cursor].strip():
        cursor -= 1
    return cursor if cursor >= 0 else None


def has_doc_block(lines: list[str], index: int) -> bool:
    cursor = previous_nonblank(lines, index)
    if cursor is None or not lines[cursor].lstrip().startswith("///"):
        return False
    while cursor >= 0 and lines[cursor].lstrip().startswith("///"):
        cursor -= 1
    return True


def check_file(path: pathlib.Path) -> list[str]:
    lines = path.read_text().splitlines()
    errors: list[str] = []
    if not lines or not lines[0].startswith("//!"):
        errors.append(f"{path}: missing module //! documentation")

    for index, line in enumerate(lines):
        if EXPORT_RE.match(line):
            if not has_doc_block(lines, index):
                errors.append(
                    f"{path}:{index + 1}: exported declaration lacks immediate /// Telosdoc"
                )
    return errors


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: check-source-docs.py <source-root>", file=sys.stderr)
        return 2

    root = pathlib.Path(sys.argv[1])
    files = sorted(root.rglob("*.telos"))
    errors: list[str] = []
    for path in files:
        errors.extend(check_file(path))

    if errors:
        print("source-docs: FAILED", file=sys.stderr)
        for error in errors:
            print(error, file=sys.stderr)
        return 1

    print(f"source-docs: ok ({len(files)} Telos files)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
