#!/usr/bin/env python3
"""Run isolated ecom compile-negative cases only after compiler readiness.

No diagnostic is approved automatically. Candidate mode collects evidence;
strict mode requires an explicitly reviewed code and source anchor.
"""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ECOM = HERE.parent
NEGATIVE = HERE / "negative"
EXPECTATIONS = HERE / "expected-diagnostics.json"


def archon_check(archon, toolchain, manifest):
    return subprocess.run(
        [archon, "--color=never", "--plain", "--diagnostic-format=json",
         "check", "--manifest-path", str(manifest), "--toolchain", str(toolchain)],
        text=True, capture_output=True,
    )


def diagnostic_records(result):
    records = []
    for line in result.stderr.splitlines():
        try:
            value = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(value, dict):
            records.append(value)
    return records


def fixture_package(directory, fixture):
    src = directory / "src"
    src.mkdir(parents=True)
    (src / ".telos").write_text("expose .main\n")
    (src / "main.telos").write_text(fixture.read_text())
    manifest = directory / "Archon.toml"
    manifest.write_text(
        '[package]\nname = "ecom_negative"\nnamespace = "ecom_negative"\n'
        'version = "0.1.0"\n\n[lib]\n\n[dependencies]\n'
        f'ecom = {{ path = {json.dumps(str(ECOM))} }}\n'
        f'measure = {{ path = {json.dumps(str(ECOM.parent.parent / "packages" / "measure"))} }}\n'
    )
    return manifest


def primary_matches(record, fixture, approved=None):
    if record.get("family") != "semantic" or record.get("severity") != "error":
        return False
    primary = record.get("primary") or {}
    source = primary.get("source")
    module = primary.get("module") or ""
    if not source or Path(source).name != "main.telos" or "ecom_negative" not in module:
        return False
    anchors = {
        index for index, line in enumerate(fixture.read_text().splitlines(), 1)
        if "// ERROR:" in line
    }
    span = primary.get("range") or {}
    start = (span.get("start") or {}).get("line")
    end = (span.get("end") or {}).get("line")
    if not isinstance(start, int):
        return False
    if not isinstance(end, int):
        end = start
    if not any(start <= anchor <= end for anchor in anchors):
        return False
    if approved is None:
        return True
    return (record.get("code") == approved.get("code")
            and approved.get("line") in anchors
            and start <= approved["line"] <= end)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archon", required=True, help="Path to compatible archon executable")
    parser.add_argument("--toolchain", required=True, type=Path)
    parser.add_argument("--candidates", action="store_true", help="Print unapproved evidence; never report it as passing")
    parser.add_argument("--case", action="append", help="Select a fixture stem; repeat as needed")
    args = parser.parse_args()
    toolchain = args.toolchain.resolve()
    approved = json.loads(EXPECTATIONS.read_text())
    fixtures = sorted(NEGATIVE.glob("*.telos"))
    if args.case:
        missing = set(args.case) - {p.stem for p in fixtures}
        if missing:
            parser.error("unknown cases: " + ", ".join(sorted(missing)))
        fixtures = [p for p in fixtures if p.stem in args.case]
    if not fixtures:
        parser.error("no fixtures selected")

    baseline = archon_check(args.archon, toolchain, ECOM / "Archon.toml")
    if baseline.returncode != 0:
        print("BLOCKED: positive ecom library does not compile; no negative result is valid.")
        print(baseline.stderr)
        return 2

    failures = 0
    with tempfile.TemporaryDirectory(prefix="ecom-negative-") as tmp:
        for fixture in fixtures:
            manifest = fixture_package(Path(tmp) / fixture.stem, fixture)
            result = archon_check(args.archon, toolchain, manifest)
            candidates = [d for d in diagnostic_records(result) if primary_matches(d, fixture)]
            contract = approved.get(fixture.stem)
            if result.returncode != 65:
                print(f"FAIL {fixture.stem}: expected semantic rejection (65), got {result.returncode}")
                print(result.stderr)
                failures += 1
            elif contract and any(primary_matches(d, fixture, contract) for d in candidates):
                print(f"PASS {fixture.stem}: {contract['code']} at line {contract['line']}")
            else:
                print(f"UNVERIFIED {fixture.stem}: no approved matching diagnostic")
                if args.candidates:
                    for item in candidates:
                        print(json.dumps(item, ensure_ascii=False))
                if not candidates:
                    print(result.stderr)
                failures += 1
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
