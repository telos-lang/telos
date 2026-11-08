#!/usr/bin/env python3
"""Combine the ratified Buildwork Markdown documents into TELOS-NEXT.md."""

from pathlib import Path


SOURCE_DIR = Path(__file__).resolve().parent
OUTPUT_PATH = SOURCE_DIR / "TELOS-NEXT.md"


def main() -> None:
    sources = sorted(
        (
            path
            for path in SOURCE_DIR.rglob("*.md")
            if path.resolve() != OUTPUT_PATH.resolve()
        ),
        key=lambda path: path.relative_to(SOURCE_DIR).as_posix(),
    )
    if not sources:
        raise SystemExit(f"No Markdown source files found under {SOURCE_DIR}")

    parts = ["# TELOS-NEXT\n\n"]
    for source in sources:
        relative_path = source.relative_to(SOURCE_DIR).as_posix()
        content = source.read_text(encoding="utf-8")

        parts.append(f"---\n\n## {relative_path}\n\n")
        parts.append(content)
        if not content.endswith("\n"):
            parts.append("\n")
        parts.append("\n")

    OUTPUT_PATH.write_text("".join(parts), encoding="utf-8")
    print(f"Wrote {OUTPUT_PATH} from {len(sources)} Markdown files.")


if __name__ == "__main__":
    main()
