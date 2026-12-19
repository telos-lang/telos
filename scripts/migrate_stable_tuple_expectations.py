#!/usr/bin/env python3
"""Deterministically migrate Stable Tuples fixture expectations to canonical dotted syntax.

Migrates all .telos fixtures under docs/workflow/plans/stable-tuples/fixtures/
(including negative/ and runtime-failures/, excluding artifact-roundtrip/) from
legacy `@expect(...)` spellings to canonical dotted `@expect.*` syntax, and
attaches explicit `@expect.diagnostic` / `@expect.error` contracts to negative
and runtime-failure fixtures.

Usage:
    python3 -B scripts/migrate_stable_tuple_expectations.py          # apply migration
    python3 -B scripts/migrate_stable_tuple_expectations.py --check  # verify zero drift
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[1]
FIXTURES_ROOT = REPO_ROOT / "docs/workflow/plans/stable-tuples/fixtures"

LEGACY_HEAD_MAP = {
    "type": "type",
    "runtimeType": "type.runtime",
    "staticValue": "value.static",
    "tuple.lookup.presence": "tuple.lookup.presence",
    "tuple.lookup.slot": "tuple.lookup.slot",
}

LEGACY_DIRECTIVE_RE = re.compile(
    r"^(\s*///\s*@expect)\((type|runtimeType|staticValue|tuple\.lookup\.presence|tuple\.lookup\.slot)\)(\s*(?:.*))$",
)

CANONICAL_DIRECTIVE_RE = re.compile(
    r"^\s*(?:///|//!)\s*@expect(?:\.[a-zA-Z0-9_.]+)?(?:\([^)]*\))?(?:\s|$)"
)

# Exact diagnostic contracts for the 14 negative/ fixtures:
# (relative_path, anchor_line_prefix, directive_line)
NEGATIVE_DIAGNOSTIC_CONTRACTS: dict[str, tuple[str, str]] = {
    "negative/closed-target-extra-label.telos": (
        "accepts((name: #n, ready: true))",
        '/// @expect.diagnostic "type.call.argument_mismatch"',
    ),
    "negative/duplicate-fixed-label.telos": (
        'let invalid = (name: "A", name: "B")',
        '/// @expect.diagnostic "type.tuple.duplicate_label"',
    ),
    "negative/float-index.telos": (
        "let invalid = t.at(1.0)",
        '/// @expect.diagnostic "type.call.argument_mismatch"',
    ),
    "negative/immutable-ordinal.telos": (
        "let t = (1, 2)",
        '//! @expect.diagnostic(phase: parse) "syntax.unrecognized_token"',
    ),
    "negative/impossible-integer-lookup.telos": (
        "let invalid = t[2]",
        '/// @expect.diagnostic "type.tuple.impossible_lookup"',
    ),
    "negative/impossible-symbol-lookup.telos": (
        "let invalid = t[#missing]",
        '/// @expect.diagnostic "type.tuple.impossible_lookup"',
    ),
    "negative/incompatible-tail-payload.telos": (
        "accepts((1, true))",
        '/// @expect.diagnostic "type.call.argument_mismatch"',
    ),
    "negative/missing-required-label.telos": (
        "accepts((1,))",
        '/// @expect.diagnostic "type.call.argument_mismatch"',
    ),
    "negative/positional-projection-of-open-tail.telos": (
        "fn invalid(_ value: (*: String)) -> String = value.0",
        '/// @expect.diagnostic "type.tuple.invalid_projection"',
    ),
    "negative/reordered-label-subtyping.telos": (
        'accepts((ready: true, name: "A"))',
        '/// @expect.diagnostic "type.call.argument_mismatch"',
    ),
    "negative/reordered-union-projection.telos": (
        "fn invalid(_ value: Reordered) -> String = value.name",
        '/// @expect.diagnostic "type.tuple.invalid_projection"',
    ),
    "negative/unknown-computed-label-prefix.telos": (
        'fn invalid(_ key: Symbol) -> (name: String, **: Bool) = ([key]: true, name: "A")',
        '/// @expect.diagnostic "type.return.mismatch"',
    ),
    "negative/unknown-expansion-prefix.telos": (
        "fn invalid(_ xs: (*: String)) -> (Int, *: String) = (*xs, 42)",
        '/// @expect.diagnostic "type.return.mismatch"',
    ),
    "negative/unstable-ordinal.telos": (
        "  return value.1",
        '  /// @expect.diagnostic "type.tuple.invalid_projection"',
    ),
}

# Exact runtime error contracts for the 2 runtime-failures/ fixtures:
RUNTIME_ERROR_CONTRACTS: dict[str, tuple[str, str]] = {
    "runtime-failures/duplicate-computed-label.telos": (
        "let invalid = duplicate(#name)",
        '/// @expect.error(kind: "DuplicateProductLabel")',
    ),
    "runtime-failures/duplicate-expansion-label.telos": (
        "let invalid = duplicate((name: \"B\"))",
        '/// @expect.error(kind: "DuplicateProductLabel")',
    ),
}


def discover_fixtures() -> list[Path]:
    return sorted(
        p
        for p in FIXTURES_ROOT.rglob("*.telos")
        if "artifact-roundtrip" not in p.parts
    )


def migrate_text(rel_path: str, text: str) -> tuple[str, int]:
    """Return (migrated_text, legacy_rewrites_count)."""
    lines = text.splitlines(keepends=True)
    out_lines: list[str] = []
    rewrites = 0

    for line in lines:
        line_ending = ""
        if line.endswith("\r\n"):
            body, line_ending = line[:-2], "\r\n"
        elif line.endswith("\n"):
            body, line_ending = line[:-1], "\n"
        else:
            body = line

        m = LEGACY_DIRECTIVE_RE.match(body)
        if m:
            prefix, legacy_arg, suffix = m.groups()
            dotted = LEGACY_HEAD_MAP[legacy_arg]
            body = f"{prefix}.{dotted}{suffix}"
            rewrites += 1
        out_lines.append(body + line_ending)

    result = "".join(out_lines)

    if rel_path in NEGATIVE_DIAGNOSTIC_CONTRACTS:
        anchor, directive = NEGATIVE_DIAGNOSTIC_CONTRACTS[rel_path]
        if "@expect.diagnostic" not in result:
            result = _insert_before_line(result, anchor, directive)
    elif rel_path in RUNTIME_ERROR_CONTRACTS:
        anchor, directive = RUNTIME_ERROR_CONTRACTS[rel_path]
        if "@expect.error" not in result:
            result = _insert_before_line(result, anchor, directive)

    return result, rewrites


def _insert_before_line(text: str, anchor: str, directive: str) -> str:
    lines = text.splitlines(keepends=True)
    for idx, line in enumerate(lines):
        stripped = line.rstrip("\r\n")
        if stripped == anchor:
            ending = line[len(stripped):] or "\n"
            lines.insert(idx, directive + ending)
            return "".join(lines)
    raise ValueError(f"Anchor line {anchor!r} not found")


def count_canonical_directives(text: str) -> int:
    return sum(1 for line in text.splitlines() if CANONICAL_DIRECTIVE_RE.match(line))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="Verify all fixtures are already canonically migrated without modifying files.",
    )
    args = parser.parse_args()

    fixtures = discover_fixtures()
    drifted: list[str] = []
    modified_files = 0
    total_rewrites = 0
    total_directives = 0

    for path in fixtures:
        rel = path.relative_to(FIXTURES_ROOT).as_posix()
        original = path.read_text(encoding="utf-8")
        migrated, rewrites = migrate_text(rel, original)
        total_rewrites += rewrites
        total_directives += count_canonical_directives(migrated)

        if migrated != original:
            if args.check:
                drifted.append(rel)
            else:
                path.write_text(migrated, encoding="utf-8")
                modified_files += 1

    if args.check:
        if drifted:
            print(
                f"ERROR: {len(drifted)} fixture(s) are not canonically migrated:",
                file=sys.stderr,
            )
            for rel in drifted:
                print(f"  - {rel}", file=sys.stderr)
            return 1
        print(
            f"OK: {len(fixtures)} fixtures verified "
            f"({total_directives} canonical @expect* directives, 0 drift)."
        )
        return 0

    print(
        f"Migrated {modified_files} of {len(fixtures)} fixtures "
        f"({total_rewrites} legacy @expect(...) rewrites, "
        f"{total_directives} total canonical @expect* directives)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
