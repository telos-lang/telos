#!/usr/bin/env python3
"""Conservative local AST variant-shape audit.

Check qualified names of package-owned syntax sums and count explicit
parenthesized constructor/pattern lanes. This is NOT Telos type checking:
it does not interpret imports, aliases, dispatch, exact-case type syntax,
or the semantics of nested value expressions.
"""
from pathlib import Path
import re

PACKAGE = Path(__file__).resolve().parent.parent
SOURCE = PACKAGE / "src"
TESTS = PACKAGE / "tests"

# Preserve offsets and line numbers while excluding strings, chars and comments.
NON_CODE = re.compile(
    r'"""[\s\S]*?"""|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|//[^\n]*|/\*[\s\S]*?\*/'
)


def mask(text):
    return NON_CODE.sub(
        lambda match: "".join("\n" if c == "\n" else " " for c in match.group()),
        text,
    )


def close_at(text, start, opening, closing):
    depth = 0
    for i in range(start, len(text)):
        if text[i] == opening:
            depth += 1
        elif text[i] == closing:
            depth -= 1
            if depth == 0:
                return i
    raise ValueError(f"unterminated {opening} at offset {start}")


def lane_count(text, opening, closing, *, declaration=False):
    """Count only top-level commas; decline ambiguous generic expressions."""
    content = text[opening + 1:closing]
    if not content.strip():
        return 0
    nesting = []
    pairs = {")": "(", "]": "[", "}": "{"}
    if declaration:
        pairs[">"] = "<"
    count = 0
    occupied = False

    for char in content:
        if char in pairs.values():
            nesting.append(char)
        elif char in pairs:
            if not nesting or nesting.pop() != pairs[char]:
                return None
        elif char in "<>" and not declaration and not nesting:
            # A top-level angle might be either generic syntax or an operator.
            # Decline this case instead of inventing a grammar in Python.
            return None
        if char == "," and not nesting:
            if occupied:
                count += 1
            occupied = False
        elif not char.isspace():
            occupied = True
    return count + int(occupied)


def collect_sums():
    sums = {}
    paths = list((SOURCE / "syntax").glob("*.telos")) + [
        SOURCE / "token.telos",
        SOURCE / "diagnostic.telos",
        SOURCE / "operators.telos",
    ]
    for path in paths:
        text = mask(path.read_text())
        for match in re.finditer(r"^export data (\w+) \{", text, re.M):
            start = match.end() - 1
            end = close_at(text, start, "{", "}")
            body = text[start + 1:end]
            variants = {}
            for variant in re.finditer(r"^  (\w+)(\(|[ \t]*$)", body, re.M):
                name = variant[1]
                if variant[2] == "(":
                    begin = variant.end() - 1
                    finish = close_at(body, begin, "(", ")")
                    count = lane_count(body, begin, finish, declaration=True)
                    assert count is not None, f"unreadable declaration {match[1]}::{name}"
                else:
                    count = 0
                assert name not in variants
                variants[name] = count
            assert variants, f"no variants for {match[1]}"
            assert match[1] not in sums
            sums[match[1]] = variants
    return sums


def main():
    sums = collect_sums()
    checked = 0
    explicit = 0
    declined = 0
    errors = []
    paths = sorted([*SOURCE.rglob("*.telos"), *TESTS.rglob("*.telos")])
    for path in paths:
        raw = path.read_text()
        text = mask(raw)
        for use in re.finditer(r"\b(\w+)::(\w+)\b", text):
            owner, case = use.groups()
            if owner not in sums:
                continue
            where = f"{path.relative_to(PACKAGE)}:{text.count(chr(10), 0, use.start()) + 1}"
            if case not in sums[owner]:
                errors.append(f"{where}: unknown case {owner}::{case}")
                continue
            checked += 1
            cursor = use.end()
            while cursor < len(text) and text[cursor].isspace():
                cursor += 1
            if cursor >= len(text) or text[cursor] != "(":
                continue
            close = close_at(text, cursor, "(", ")")
            # Count the raw slices so a quoted literal still occupies a lane.
            # Strings/comments are masked to a non-whitespace marker only at
            # their first byte, with their internal punctuation removed.
            content = raw[cursor:close + 1]
            countable = NON_CODE.sub(
                lambda match: (" " if match.group().startswith(("//", "/*")) else "x") +
                "".join("\n" if c == "\n" else " " for c in match.group()[1:]),
                content,
            )
            count = lane_count(countable, 0, len(countable) - 1)
            if count is None:
                declined += 1
                continue
            explicit += 1
            wanted = sums[owner][case]
            if count != wanted:
                errors.append(f"{where}: {owner}::{case} has {count} lanes; declaration has {wanted}")
    if errors:
        raise SystemExit("\n".join(errors))
    print(f"{len(sums)} local syntax sums; {checked} qualified case references; "
          f"{explicit} explicit lane counts checked; {declined} ambiguous expressions declined")


if __name__ == "__main__":
    main()
