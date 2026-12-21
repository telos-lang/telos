#!/usr/bin/env python3
"""Read-only source census. Candidate matches are not resolved semantic dependencies."""
import hashlib
import json
import re
import subprocess
from collections import Counter
from pathlib import Path

PLAN = Path(__file__).resolve().parent.parent
REPO = Path(subprocess.check_output(["git", "-C", str(PLAN), "rev-parse", "--show-toplevel"], text=True).strip())
PATTERNS = {
    "proper_names": r"\b(?:Pack|PositionalPack|LabeledPack|CompletePack|EmptyPack)\b",
    "cursor_api": r"\b(?:positionalView|labeledView|PositionalPackView|LabeledPackView|PositionalTypePackView|LabeledTypePackView)\b",
    "descriptor": r"\b(?:PackElementDescriptor|PackTailDescriptor|PackShapeDescriptor)\b",
    "kinded_names": r"\b(?:TypePack|LabeledTypePack|CompleteTypePack|TypePackConcat|LabeledTypePackConcat|PackRepr|PackLane|TupleFromPacks|CallableFromPacks)\b",
    "proper_or_shared_rust": r"\b(?:PackType|PackFromPacks|ScopedPackType|ScopedPackRemainder|StaticPack\w*|ArtifactStaticPack\w*|PackObject|PackStorage|PackView|PackProductShape|OpenPack|PackFormationError|RuntimePackRemainder|pack_class|empty_pack|is_empty_pack|finish_pack\w*|pack_view\w*|alloc_pack\w*|intern_pack_static_values|project_proper_rest_pack|capture_\w*rest_pack\w*)\b",
    "transport": r"\b(?:ArgumentPackBuilderObject|PackBuilder\w*|RuntimeCallKeyPack|compile_dynamic_pack_items|NewArgumentPack|PackPushPositional|PackReserve\w*|PackFill\w*|PackExpand\w*|PackTryExpand\w*|InvokePack|SuperSendPack|FinishTuplePack|FinishPack|BuildStaticPack|BuildPack|CALL_REQUIREMENT_PACK)\b",
    "legacy_import": r"universe[.:]pack\b|\.pack import\b",
}
patterns = {k: re.compile(v) for k, v in PATTERNS.items()}

def source_paths():
    roots = [str(p.relative_to(REPO)) for p in sorted(REPO.glob("telos-*")) if p.is_dir()]
    commands = [
        ["rg", "--files", "--hidden", "packages", "-g", "*.telos"],
        ["rg", "--files", "--hidden", *roots, "-g", "*.rs", "-g", "!**/target/**"],
    ]
    return sorted({p for cmd in commands for p in subprocess.check_output(cmd, cwd=REPO, text=True).splitlines()})

def main():
    paths = source_paths()
    files = {}
    roots = Counter()
    category_files = Counter()
    universe = []
    for rel in paths:
        path = REPO / rel
        data = path.read_bytes()
        lines = data.decode("utf-8").splitlines()
        matches = {}
        for i, line in enumerate(lines, 1):
            for k, pattern in patterns.items():
                if pattern.search(line):
                    matches.setdefault(k, []).append(i)
        if not matches:
            continue
        root = "/".join(rel.split("/")[:2]) if rel.startswith("packages/") else rel.split("/")[0]
        roots[root] += 1
        category_files.update(matches.keys())
        if rel.startswith("packages/universe/src/"):
            universe.append(rel)
        files[rel] = {"sha256": hashlib.sha256(data).hexdigest(), "line_count": len(lines), "candidate_lines_by_category": matches}
    report = {
        "scope": "rg-visible package Telos files (including hidden module roots) and Rust source files under telos-* crates, including tests; ignored/generated/unlisted roots, resolution and implicit flows are not exhaustively covered",
        "warning": "Lexical candidates only; comments, unrelated packing and private terms may match; inferred consumers may have no match. Do not use zero hits as deletion proof.",
        "head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPO, text=True).strip(),
        "patterns": PATTERNS,
        "scanned_files": len(paths),
        "candidate_files": len(files),
        "universe_source_candidates": universe,
        "candidate_files_by_root": dict(sorted(roots.items())),
        "candidate_files_by_category": dict(sorted(category_files.items())),
        "files": files,
    }
    print(json.dumps(report, indent=2, ensure_ascii=False))

if __name__ == "__main__":
    main()
