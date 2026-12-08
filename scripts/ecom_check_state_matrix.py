#!/usr/bin/env python3
"""Isolated Ecom check-state experiment, using an existing Archon executable."""
import argparse
import json
import subprocess
import tempfile
import time
from pathlib import Path

from archon_check_benchmark import copy_package_closure, clear_package_state, sha256, run_text

ROOT = "examples/ecom"
MANIFEST = ROOT + "/Archon.toml"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--dependency-edits-only", action="store_true")
    parser.add_argument("--private-dependency-only", action="store_true", help="Verify only build/check/private dependency edit/revert")
    parser.add_argument("--require-historical-restore", action="store_true", help="Require zero semantic updates after dependency reversion in focused matrix")
    args = parser.parse_args()
    if args.require_historical_restore and not args.private_dependency_only:
        parser.error("--require-historical-restore requires --private-dependency-only")
    repo = Path(__file__).resolve().parent.parent
    binary = args.binary.resolve(strict=True)
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    report = {"binary": str(binary), "sha256": sha256(binary),
              "commit": run_text(["git", "rev-parse", "HEAD"], cwd=repo),
              "universe_sha256": sha256(repo / "artifacts/universe.telosc"), "runs": []}
    with tempfile.TemporaryDirectory(prefix="ecom-state-matrix-") as temp:
        sandbox = Path(temp) / "workspace"
        sandbox.mkdir()
        target = Path(temp) / "target"
        copied = set()
        copy_package_closure(repo, sandbox, MANIFEST, copied, include_state=False)
        if args.dependency_edits_only or args.private_dependency_only:
            copy_package_closure(repo, sandbox, "packages/slotmap/Archon.toml", copied, include_state=False)
        clear_package_state(sandbox, copied)
        report["packages"] = sorted(copied)

        def state():
            return {p: {f.name: f.read_text().strip() for f in
                        sorted((sandbox / p / ".telos/current").glob("*")) if f.is_file()}
                    for p in sorted(copied)}

        def artifacts(pointers):
            result = {}
            for package, profiles in pointers.items():
                result[package] = {}
                for profile, key in profiles.items():
                    data = (sandbox / package / ".telos/generations" / key / "manifest").read_bytes()
                    assert data[:8] == b"TELOSGNM" and int.from_bytes(data[8:12], "little") in (1, 2)
                    offset = 12
                    def skip_string():
                        nonlocal offset
                        length = int.from_bytes(data[offset:offset + 4], "little")
                        offset += 4 + length
                    skip_string()
                    present = data[offset]
                    offset += 1
                    assert present in (0, 1)
                    if present:
                        skip_string()
                    skip_string()
                    skip_string()
                    assert data[offset:offset + 32].hex() == key
                    result[package][profile] = data[offset + 32:offset + 64].hex()
            return result

        def run(label, action="check", edit=None):
            before = state()
            before_artifacts = artifacts(before)
            perf = output / (label + ".json")
            cmd = [str(binary), "--perf-report", str(perf), "--perf-level", "detailed",
                   "--perf-run-id", label, action, "--toolchain", str(repo),
                   "--manifest-path", str(sandbox / MANIFEST), "--target-dir",
                   str(target), "--offline", "--plain"]
            start = time.perf_counter()
            proc = subprocess.run(cmd, cwd=sandbox, capture_output=True, text=True)
            wall = (time.perf_counter() - start) * 1000
            (output / (label + ".stdout.log")).write_text(proc.stdout)
            (output / (label + ".stderr.log")).write_text(proc.stderr)
            phases = {}
            counters = {}
            if perf.exists():
                perf_data = json.loads(perf.read_text())
                counters = perf_data.get("counters", {})
                for span in perf_data["spans"]:
                    item = phases.setdefault(span["phase"], {"count": 0, "ms": 0})
                    item["count"] += 1
                    item["ms"] += span["duration_ns"] / 1e6
            after = state()
            entry = {"scenario": label, "action": action, "wall_ms": wall,
                     "exit": proc.returncode, "before": before, "after": after,
                     "before_artifacts": before_artifacts, "after_artifacts": artifacts(after),
                     "edit": edit, "phases": phases, "counters": counters}
            report["runs"].append(entry)
            (output / "matrix.json").write_text(json.dumps(report, indent=2))
            print(label, round(wall, 2), "exit", proc.returncode,
                  "root pointers", len(entry["after"][ROOT]),
                  "capture", phases.get("package.capture.total", {}), flush=True)
            if proc.returncode:
                raise RuntimeError(f"{label} failed: see stderr log")
            return entry

        def edited(label, relative, old, new):
            source = sandbox / relative
            original = source.read_bytes()
            assert original.count(old) == 1, relative
            source.write_bytes(original.replace(old, new))
            try:
                run(label, edit={"file": relative, "old": old.decode(), "new": new.decode()})
            finally:
                source.write_bytes(original)
            run(label + "-restored")

        if args.dependency_edits_only or args.private_dependency_only:
            run("D0-build", "build")
            run("D0-check")
            edited("E2-private-dependency-body", "packages/measure/src/dimension/dimension.telos",
                   b"    match terms {\n      DimensionTerms::Empty => 0\n\n      DimensionTerms::Cons(term, rest) => {\n        if term.axis == axis",
                   b"    match terms {\n      DimensionTerms::Empty => (0 + 0)\n\n      DimensionTerms::Cons(term, rest) => {\n        if term.axis == axis")
            if args.private_dependency_only:
                baseline, changed, restored = report["runs"][1:]
                assert changed["phases"].get("semantic.update.total", {}).get("count", 0) > 0
                assert restored["after_artifacts"]["packages/measure"] == baseline["after_artifacts"]["packages/measure"], "Measure artifact identity did not revert"
                # Measure may rebuild during source reversion, but Ecom root must
                # not run a new CheckOnly capture or replace the root generation.
                assert restored["after"][ROOT] == baseline["after"][ROOT]
                assert restored["phases"].get("package.capture.total", {}).get("count", 0) == 0
                if args.require_historical_restore:
                    assert restored["phases"].get("semantic.update.total", {}).get("count", 0) == 0
                    assert restored["counters"].get("historical_generation_restore_count", 0) == 1
                    assert restored["counters"].get("callable_body_recomputed", 0) == 0
                return
            edited("E3-public-dependency-signature", "packages/measure/src/exact/rational.telos",
                   b"  /// Constructs an integral rational.\n",
                   b"  const Self.perfMatrixProbe(_ value: Int) -> Int = value\n\n  /// Constructs an integral rational.\n")
            edited("E4-add-dependency", MANIFEST, b"[dependencies]\n",
                   b'[dependencies]\nslotmap = { path = "../../packages/slotmap" }\n')
            return

        run("C0-cold")
        assert "packages/testkit" in copied
        clear_package_state(sandbox, copied - {"packages/testkit"})
        # Testkit's generation remains; projections remain in the target dir.
        run("C1-testkit-only")
        run("C2-dependencies-ready")
        run("W0-check-after-check")
        run("W1-build", "build")
        run("W1-check-after-build")
        source = sandbox / ROOT / "src/stress.telos"
        original = source.read_bytes()
        old = b"let _ = priceBatch(10000)"
        assert original.count(old) == 1
        source.write_bytes(original.replace(old, b"let _ = priceBatch(10001)"))
        try:
            run("E1-root-body-edit", edit={"file": ROOT + "/src/stress.telos", "old": old.decode(), "new": "let _ = priceBatch(10001)"})
        finally:
            source.write_bytes(original)
        run("E1-restored")
        objects = list((sandbox / ROOT / ".telos/objects").glob("*/*"))
        objects = [p for p in objects if p.is_file()]
        assert len(objects) == 1, f"expected one root object, found {objects}"
        obj = objects[0]
        original = obj.read_bytes()
        assert original
        obj.write_bytes(bytes([original[0] ^ 1]) + original[1:])
        report["corrupted_object"] = obj.name
        try:
            run("H1-corrupt-root-object")
        finally:
            obj.write_bytes(original)
        run("H1-restored")


if __name__ == "__main__":
    main()
