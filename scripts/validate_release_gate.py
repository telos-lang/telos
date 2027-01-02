#!/usr/bin/env python3
"""Validate the Stable Tuples G8 evidence envelope and acceptance ledger.

Structural validation uses the normative Draft 2020-12 schema. Acceptance
also checks references, hashes and mandatory coverage. It does not replace
review of the actual measurements and semantic results (specification 43).

Manifest validation requires jsonschema 4.x. The standalone TDR registry check
uses only the standard library.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
from datetime import date
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
SCHEMA_PATH = (
    REPO_ROOT / "docs/workflow/plans/language/tuples/qualification"
    / "evidence-manifest-v1.schema.json"
)
# Stable IDs for the minimum G8 acceptance inventory. Additional mandatory
# obligations can and must be included when an owning specification requires
# more granular evidence.
MANDATORY_OBLIGATIONS = frozenset(
    [f"P{i:02d}" for i in range(1, 14)]
    + [
        "ControlA", "ControlB", "ControlC", "ControlD",
        "Corpus38", "Spec41", "MiriAst",
        "BroadSemantic", "BroadCore", "ReleaseBenchmarks",
        "SchemaCutover", "MigrationRetirement", "NormativeDocs",
        "Rustfmt", "ClippyDefault", "ClippyPerf", "VscodeE2E",
        "TDRRegistry",
    ]
)
MANDATORY_PREREQUISITES = frozenset(f"G{i}" for i in range(8))

TDR_FILE = re.compile(r"([0-9]{4,})-[a-z0-9]+(?:-[a-z0-9]+)*\.md")
TDR_ROW = re.compile(
    r"\|\s*\[(TDR-[0-9]+)\]\(\./([^)]+)\)\s*\|\s*([^|]+?)\s*\|\s*"
    r"(Accepted|Superseded|Retired)\s*\|\s*\S.*\?\s*\|"
)
TDR_SECTIONS = (
    "Decision", "Context", "Rules", "Examples", "Rationale and alternatives",
    "Consequences", "Evidence and limits", "History", "References",
)


def _tdr_metadata(header: str) -> dict:
    """Read the flat YAML profile in GUIDE.md without a YAML dependency."""
    fields = {}
    for line in header.splitlines():
        key, sep, value = line.partition(": ")
        if not sep or not re.fullmatch(r"[a-z_]+", key) or key in fields:
            raise ValueError(f"invalid or duplicate frontmatter key: {key!r}")
        # Bare tokens are used for IDs and enums. JSON strings and arrays
        # are valid YAML and keep quoting unambiguous across readers.
        if key in ("id", "status", "basis") and re.fullmatch(r"[A-Za-z][A-Za-z0-9-]*", value):
            fields[key] = value
        else:
            fields[key] = json.loads(value)
    return fields


def _tdr_prose(text: str) -> str:
    """Ignore Markdown-looking examples when scanning headings and local links."""
    return re.sub(r"^```[^`\n]*\n.*?^```[ \t]*$", "", text, flags=re.M | re.S)


def _tdr_local_links(path: Path, prose: str) -> list[str]:
    """Check current-series links only. Historical citations are independent."""
    errors = []
    for label, rel in re.findall(r"\[([^\]\n]*)\]\((\./[^)\n]+)\)", prose):
        target = path.parent / rel.split("#", 1)[0]
        if not target.is_file() or target.resolve().parent != path.parent.resolve():
            errors.append(f"broken TDR link in {path.name}: {rel}")
        elif match := re.fullmatch(r"TDR-([0-9]+)", label):
            if not target.name.startswith(f"{match[1]}-"):
                errors.append(f"{path.name}: {label} points to a different record: {rel}")
    return errors


def _check_tdr_record(path: Path, ident: str, title: str, status: str, ids: set[str]) -> list[str]:
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeError) as exc:
        return [f"cannot read TDR: {exc}"]
    header, end, body = text.removeprefix("---\n").partition("\n---\n")
    if not text.startswith("---\n") or not end:
        return ["missing or unterminated frontmatter"]
    try:
        meta = _tdr_metadata(header)
    except ValueError as exc:
        return [f"invalid frontmatter: {exc}"]

    errors = []
    for key, expected in (("id", ident), ("title", title), ("status", status.lower())):
        if meta.get(key) != expected:
            errors.append(f"frontmatter {key} must match registry: expected {expected!r}")
    if meta.get("basis") not in ("existing-rule", "new-decision"):
        errors.append("invalid or missing basis")
    for key in ("summary", "evidence_revision"):
        if not isinstance(meta.get(key), str) or not meta[key].strip():
            errors.append(f"missing or empty {key}")
    previous = None
    for key in ("decided", "recorded", "updated"):
        if key == "decided" and key not in meta:
            continue
        value = meta.get(key)
        try:
            if not isinstance(value, str) or date.fromisoformat(value).isoformat() != value:
                raise ValueError
        except ValueError:
            errors.append(f"invalid or missing {key} date (YYYY-MM-DD)")
            continue
        if previous and value < previous:
            errors.append(f"{key} predates {previous}")
        previous = value

    for key in ("topics", "authority", "related", "amends", "supersedes", "superseded_by"):
        values = meta.get(key, [])
        required = key in ("topics", "authority") or (key == "superseded_by" and status == "Superseded")
        if (not isinstance(values, list) or (required and not values)
                or not all(isinstance(v, str) and v.strip() for v in values)):
            errors.append(f"invalid or missing {key} list")
        elif key not in ("topics", "authority"):
            for target in values:
                if target == ident or target not in ids:
                    errors.append(f"invalid {key} reference: {target}")

    prose = _tdr_prose(body)
    errors.extend(_tdr_local_links(path, prose))
    if not body.lstrip().startswith(f"# {ident} — {title}\n"):
        errors.append("heading must match registry ID and title")
    headings = re.findall(r"^## (.+)$", prose, re.M)
    if tuple(headings) != TDR_SECTIONS:
        errors.append("missing, extra or out-of-order sections (see TEMPLATE.md)")
    return errors


def check_tdr_links(root: Path = REPO_ROOT) -> list[str]:
    """Check the flat TDR registry against the numbered records in this checkout."""
    directory = root / "docs/decisions"
    readme = directory / "README.md"
    if not readme.is_file():
        return [f"missing TDR registry: {readme}"]
    try:
        text = _tdr_prose(readme.read_text(encoding="utf-8"))
    except (OSError, UnicodeError) as exc:
        return [f"cannot read TDR registry: {exc}"]
    errors = _tdr_local_links(readme, text)

    # Only table rows in the Decisions section register an ID. A citation
    # elsewhere in the README cannot stand in for a missing registration.
    section = ("\n" + text).partition("\n## Decisions\n")[2].partition("\n## ")[0]
    rows = []
    for line in section.splitlines():
        if "[TDR-" not in line:
            continue
        match = TDR_ROW.fullmatch(line.strip())
        if match is None:
            errors.append(f"invalid TDR registry row: {line}")
        else:
            rows.append(match.groups())
    if not rows:
        errors.append("empty TDR registry: expected TDR-0001")

    ids = {row[0] for row in rows}
    registered = set()
    for number, (ident, name, title, status) in enumerate(rows, 1):
        expected = f"TDR-{number:04d}"
        if ident != expected:
            errors.append(f"expected {expected} in registry, found {ident}")
        match = TDR_FILE.fullmatch(name)
        if not match or f"TDR-{match[1]}" != ident:
            errors.append(f"{ident}: invalid or mismatched filename: {name}")
            continue
        if name in registered:
            errors.append(f"duplicate TDR registration: {name}")
            continue
        registered.add(name)
        path = directory / name
        if path.is_symlink():
            errors.append(f"{name}: TDR must be a regular file")
        elif path.is_file():
            issues = _check_tdr_record(path, ident, title, status, ids)
            errors.extend(f"{name}: {issue}" for issue in issues)

    for path in sorted(directory.glob("[0-9]*.md")):
        if path.name not in registered:
            errors.append(f"unregistered TDR file: {path.name}")
    return errors


def _digest_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def _validate_file(record: dict, root: Path, errors: list[str], owner: str) -> Path | None:
    """Resolve repository-relative evidence without accepting external paths."""
    supplied = Path(record["path"])
    path = (root / supplied).resolve()
    if supplied.is_absolute() or not path.is_relative_to(root.resolve()):
        errors.append(f"{owner}: evidence must be repository-relative: {supplied}")
        return None
    if not path.is_file():
        errors.append(f"{owner}: evidence file missing: {supplied}")
        return None
    try:
        actual = _digest_file(path)
    except OSError as exc:
        errors.append(f"{owner}: cannot read {supplied}: {exc}")
        return None
    if actual != record["sha256"]:
        errors.append(f"{owner}: SHA-256 mismatch: {supplied}")
        return None
    return path


def _index(rows: list[dict], kind: str, errors: list[str], key: str = "id") -> dict:
    result = {}
    for row in rows:
        ident = row[key]
        if ident in result:
            errors.append(f"duplicate {kind} {key}: {ident}")
        else:
            result[ident] = row
    return result


def _read_manifest(path: Path, validator, errors: list[str]) -> dict | None:
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        errors.append(f"cannot read manifest {path}: {exc}")
        return None
    violations = list(validator.iter_errors(data))
    for violation in violations:
        location = "/".join(map(str, violation.absolute_path)) or "<root>"
        errors.append(f"{path.name}:{location}: {violation.message}")
    return None if violations else data


def _validate_envelope(data: dict, root: Path, errors: list[str]) -> tuple[dict, dict]:
    snapshots = _index(data["snapshots"], "snapshot", errors)
    runs = _index(data["runs"], "run", errors)
    obligations = _index(data["obligations"], "obligation", errors)
    comparisons = _index(data["comparisons"], "comparison", errors)
    prerequisites = _index(data["prerequisites"], "prerequisite", errors, "gate")
    primary = data["primary_snapshot"]
    if primary not in snapshots:
        errors.append(f"unknown primary snapshot: {primary}")

    for ident, snapshot in snapshots.items():
        for field in (
            "inputs", "specifications", "corpus", "compiler", "vm",
            "universe", "dependencies", "configuration",
        ):
            if field in snapshot:
                _validate_file(snapshot[field], root, errors, f"snapshot {ident}.{field}")

    for ident, run in runs.items():
        if run["snapshot_id"] not in snapshots:
            errors.append(f"run {ident}: unknown snapshot {run['snapshot_id']}")
        _validate_file(run["configuration"], root, errors, f"run {ident}.configuration")
        for record in run["evidence"]:
            _validate_file(record, root, errors, f"run {ident}.evidence")

    # A comparison must name both existing snapshots and actual runs on them.
    # Pass evidence from another snapshot must explicitly participate in a
    # comparison to the primary snapshot; semantic equivalence remains reviewable.
    compared_runs = set()
    for ident, comparison in comparisons.items():
        sides = {comparison["left_snapshot"], comparison["right_snapshot"]}
        if not sides <= snapshots.keys():
            errors.append(f"comparison {ident}: unknown snapshot(s): {sorted(sides - snapshots.keys())}")
        if len(sides) != 2:
            errors.append(f"comparison {ident}: distinct snapshots required")
        selected = set()
        for run_id in comparison["run_ids"]:
            run = runs.get(run_id)
            if run is None:
                errors.append(f"comparison {ident}: unknown run {run_id}")
            elif run["snapshot_id"] not in sides:
                errors.append(f"comparison {ident}: run {run_id} is outside its snapshots")
            else:
                selected.add(run["snapshot_id"])
        if selected != sides:
            errors.append(f"comparison {ident}: missing run for a comparison snapshot")
        elif primary in sides:
            compared_runs.update(comparison["run_ids"])

    for ident, obligation in obligations.items():
        if obligation["status"] == "Pass" and not obligation["run_ids"]:
            errors.append(f"obligation {ident}: no runs")
        for run_id in obligation["run_ids"]:
            run = runs.get(run_id)
            if run is None:
                errors.append(f"obligation {ident}: unknown run {run_id}")
                continue
            if obligation["status"] != "Pass":
                continue
            # A raw nonzero process result is not by itself a passing negative
            # test. Wrap expected failures in a harness asserting the exact
            # phase/reason and returning success; retain its raw evidence.
            if run["outcome"] != "Completed" or run["exit_code"] != 0:
                errors.append(f"obligation {ident}: Pass backed by unsuccessful run {run_id}")
            if run["snapshot_id"] != primary and run_id not in compared_runs:
                errors.append(f"obligation {ident}: run {run_id} lacks primary-snapshot comparison")
            if obligation["evidence_class"] in {"semantic", "runtime", "integration", "physical"}:
                snapshot = snapshots.get(run["snapshot_id"], {})
                for field in ("compiler", "vm", "universe"):
                    if field not in snapshot:
                        errors.append(f"obligation {ident}: snapshot lacks {field} provenance")

    return obligations, prerequisites


def validate_manifest(manifest_path: Path, root: Path = REPO_ROOT) -> list[str]:
    """Validate a G8 release manifest; return every detected acceptance error."""
    errors: list[str] = []
    try:
        from jsonschema import Draft202012Validator, SchemaError
    except ImportError:
        return ["manifest validation requires jsonschema 4.x (see requirements-release-gate.txt)"]
    try:
        schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
        Draft202012Validator.check_schema(schema)
        validator = Draft202012Validator(schema)
    except (OSError, ValueError, SchemaError) as exc:
        return [f"cannot load qualification schema: {exc}"]

    data = _read_manifest(manifest_path, validator, errors)
    if data is None:
        return errors
    obligations, prerequisites = _validate_envelope(data, root, errors)
    if data["gate"] != "G8":
        errors.append(f"expected G8 release manifest, got {data['gate']}")
    if data["status"] != "Pass":
        errors.append(f"G8 is not qualified: {data['status']}")

    for ident in sorted(MANDATORY_OBLIGATIONS - obligations.keys()):
        errors.append(f"missing mandatory obligation: {ident}")
    for ident, obligation in obligations.items():
        if ident in MANDATORY_OBLIGATIONS and not obligation["mandatory"]:
            errors.append(f"required obligation {ident} marked optional")
        if (obligation["mandatory"] or ident in MANDATORY_OBLIGATIONS) and obligation["status"] != "Pass":
            errors.append(f"mandatory obligation {ident} is {obligation['status']}")

    for gate in sorted(MANDATORY_PREREQUISITES - prerequisites.keys()):
        errors.append(f"missing prerequisite: {gate}")
    for gate, prerequisite in prerequisites.items():
        if prerequisite["status"] != "Pass" or "manifest" not in prerequisite:
            errors.append(f"prerequisite {gate}: requires a passing, digested manifest")
            continue
        path = _validate_file(prerequisite["manifest"], root, errors, f"prerequisite {gate}")
        if path is None:
            continue
        if path == manifest_path.resolve():
            errors.append(f"prerequisite {gate}: self-reference")
            continue
        predecessor = _read_manifest(path, validator, errors)
        if predecessor is None:
            continue
        if predecessor["gate"] != gate or predecessor["status"] != "Pass":
            errors.append(f"prerequisite {gate}: manifest gate/status mismatch")
        prior_obligations, _ = _validate_envelope(predecessor, root, errors)
        if not any(row["mandatory"] for row in prior_obligations.values()):
            errors.append(f"prerequisite {gate}: no mandatory obligations")
        for ident, row in prior_obligations.items():
            if row["mandatory"] and row["status"] != "Pass":
                errors.append(f"prerequisite {gate}: mandatory obligation {ident} is {row['status']}")
    return errors


def check_schemas(root: Path = REPO_ROOT) -> list[str]:
    """Pin this candidate's wire inventory and the V45–48 Tuple ABI window."""
    artifact = root / "telos-compiler-artifact/src"
    errors = []
    families = [
        (artifact / "semantic/world.rs", "SEMANTIC_WORLD_SCHEMA", 76),
        (artifact / "semantic/type_store.rs", "TYPE_GRAPH_SCHEMA", 13),
        (artifact / "semantic/static_value.rs", "STATIC_VALUE_GRAPH_SCHEMA", 6),
        (artifact / "executable/mod.rs", "EXECUTABLE_SCHEMA", 48),
        (artifact / "executable/mod.rs", "PORTABLE_BYTECODE_ABI", 21),
    ]
    for path, prefix, expected in families:
        source = path.read_text()
        values = re.findall(rf"pub const {prefix}_V(\d+): u32 = (\d+);", source)
        if not values or max(int(v) for v, _ in values) != expected or any(a != b for a, b in values):
            errors.append(f"review {prefix} version inventory (expected V{expected})")
        current = re.search(rf"pub const {prefix}_CURRENT: u32 = (\w+);", source)
        if current and current[1] != f"{prefix}_V{expected}":
            errors.append(f"{prefix}_CURRENT disagrees with latest schema")
    header = (root / "telos-type-meta/src/header.rs").read_text()
    if "pub const TYPE_METADATA_SCHEMA_VERSION: u32 = 29;" not in header:
        errors.append("review type metadata schema (expected 29)")
    image = (artifact / "executable/image.rs").read_text()
    arms = re.findall(r"((?:super::EXECUTABLE_SCHEMA_V\d+\s*\|?\s*)+)=>\s*"
                      r"self.compatibility.portable_bytecode_abi\s*==\s*super::PORTABLE_BYTECODE_ABI_V21\b", image)
    if {int(v) for arm in arms for v in re.findall(r"_V(\d+)", arm)} != set(range(45, 49)):
        errors.append("review executable V45–48 and ABI 21 compatibility")
    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path)
    parser.add_argument("--check-tdrs", action="store_true",
                        help="check the numbered registry, frontmatter and sections in docs/decisions")
    parser.add_argument("--check-schemas", action="store_true")
    args = parser.parse_args()
    if not any(vars(args).values()):
        parser.error("select --manifest, --check-tdrs or --check-schemas")
    errors = []
    if args.check_tdrs or args.manifest:
        errors.extend(check_tdr_links())
    if args.check_schemas or args.manifest:
        errors.extend(check_schemas())
    if args.manifest:
        errors.extend(validate_manifest(args.manifest))
    label = "G8 evidence" if args.manifest else "Selected inventory checks"
    print(label, "failed" if errors else "passed")
    for error in errors:
        print("-", error)
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
