#!/usr/bin/env python3
"""M6 cross-binary Archon controls. Run only after all arms are built/prepared.

Usage: python3 benchmarks/vm/rif-m6-layout.py --arm base=/path/to/checkout \
    --arm layout=/path/to/checkout --arm rif=/path/to/checkout \
    --arm previous=/path/to/checkout --output /tmp/m6-results.json

Requires Python 3.11+ (standard-library tomllib). Each checkout has its own .telos/rif-m6-toolchain/toolchain.toml, matching Universe artifact, packages,
and target/release/archon. Copy rif-layout-control into each checkout before
running. Run `--verify-only` to produce a parity certificate, then pass it to
`--parity-evidence` for a separate quiet timing run. `--smoke` checks the parity test and benchmark registration once per
arm on a busy host; its measurements are explicitly not acceptance evidence.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys
import tomllib

ROWS = {
    "pricingEnterpriseBatch": "examples/ecom/Archon.toml",
    "signedFiscalRoundingBatch": "examples/ecom/Archon.toml",
    "genericDispatchControl": "benchmarks/vm/rif-layout-control/Archon.toml",
}
BENCH = re.compile(r"^\s*BENCH (.+): (\d+) ns/iter \((\d+) measured, (\d+) warmup, (\d+) ns total\) \[([0-9a-fA-F]{32})\]$", re.MULTILINE)
PROVENANCE_KEYS = ("revision", "archon_sha256", "universe_sha256", "toolchain_sha256", "control_sha256", "source_tree", "root", "workload_root")
BUILD_PROCS = {"rustc", "cargo", "cc", "clang", "ld", "lld", "swift-frontend"}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(root, args):
    proc = subprocess.run(args, cwd=root, capture_output=True, text=True)
    if proc.returncode:
        raise RuntimeError(f"{root}: {args} exited {proc.returncode}\n{proc.stdout}\n{proc.stderr}")
    return proc.stdout, proc.stderr


def quiet_check(where):
    load = os.getloadavg()[0]
    limit = 0.5 if where == "preflight" else 1.5
    out = subprocess.check_output(["ps", "-Ao", "pid=,pcpu=,comm="], text=True)
    busy = []
    for line in out.splitlines():
        pid, cpu, command = line.split(None, 2)
        if float(cpu) >= 20 and Path(command).name in BUILD_PROCS:
            busy.append((pid, cpu, command))
    if load > limit or busy:
        raise RuntimeError(f"contended run ({where}): load1={load:.2f}, limit={limit}; build processes={busy}")
    return load


def parse_benchmark(stdout, row):
    records = BENCH.findall(stdout)
    if len(records) != 1:
        raise ValueError(f"{row}: expected exactly one BENCH record, got {len(records)}\n{stdout}")
    name, per_iter, measured, warmup, total, test_id = records[0]
    if not name.endswith(f"::{row}()"):
        raise ValueError(f"wrong benchmark: {name}")
    measured, warmup, total, per_iter = map(int, (measured, warmup, total, per_iter))
    if measured < 5 or warmup != 3 or total <= 0 or total // measured != per_iter:
        raise ValueError(f"invalid measurement: {records[0]}")
    return {"name": name, "test_id": test_id.lower(), "measured": measured,
            "warmup": warmup, "total_ns": total, "ns_per_iter": total / measured}


def toolchain_root(root):
    return root / ".telos/rif-m6-toolchain"


def bench(root, workload, row):
    stdout, stderr = run(workload, [str(root / "target/release/archon"), "bench", "--toolchain", str(toolchain_root(root)),
                                "--manifest-path", str(workload / ROWS[row]), "--lib", "--offline", "--filter", row])
    if "[runtime-counters]" in stdout + stderr or "[opcode-histogram]" in stdout + stderr:
        raise RuntimeError(f"{root}: instrumented executable cannot supply release timing")
    record = parse_benchmark(stdout, row)
    return {**record, "stdout": stdout, "stderr": stderr}


def provenance(root, workload):
    toolchain = toolchain_root(root) / "toolchain.toml"
    universe = toolchain.parent / tomllib.loads(toolchain.read_text())["universe"]
    control = workload / "benchmarks/vm/rif-layout-control"
    revision = run(root, ["git", "rev-parse", "HEAD"])[0].strip()
    status = run(root, ["git", "status", "--porcelain"])[0]
    source_tree = run(root, ["git", "ls-tree", "HEAD", "examples/ecom", "packages", "Cargo.toml", "Cargo.lock"])[0]
    workload_tree = run(workload, ["git", "ls-tree", "HEAD", "examples/ecom", "packages", "Cargo.toml", "Cargo.lock"])[0]
    if workload_tree != source_tree:
        raise RuntimeError(f"{workload}: workload tree differs from binary revision {revision}")
    dirty_sources = run(workload, ["git", "status", "--porcelain", "--", "examples/ecom", "packages", "Cargo.toml", "Cargo.lock"])[0]
    if dirty_sources:
        raise RuntimeError(f"{root}: workload/dependency inputs changed: {dirty_sources}")
    return {"root": str(root), "workload_root": str(workload), "revision": revision, "status": status, "source_tree": source_tree,
            "archon_sha256": digest(root / "target/release/archon"),
            "universe_sha256": digest(universe),
            "toolchain_sha256": digest(toolchain),
            "control_sha256": {str(p.relative_to(control)): digest(p) for p in
                               [control / "Archon.toml", control / "src/.telos", control / "src/control.telos"]}}


def assert_same_provenance(expected, actual):
    if set(expected) != set(actual):
        raise RuntimeError("measurement arm set changed")
    for label in expected:
        for key in PROVENANCE_KEYS:
            if expected[label][key] != actual[label][key]:
                raise RuntimeError(f"{label}: provenance mismatch: {key}")


def validate_parity(certificate, before):
    if certificate.get("mode") != "parity_only":
        raise RuntimeError("expected an independent parity certificate")
    assert_same_provenance(certificate["arms"], before)
    if set(certificate["parity"]) != set(before):
        raise RuntimeError("parity certificate arm set mismatch")
    for label, rows in certificate["parity"].items():
        expected = {(ROWS["genericDispatchControl"], "genericDispatchControlParity"): 1,
                    (ROWS["pricingEnterpriseBatch"], None): 84}
        for row in rows:
            key = (row["manifest"], row["filter"])
            count = expected.pop(key, None)
            if count is None or not re.search(rf"\b{count} passed, 0 failed, 0 skipped,", row["stdout"]):
                raise RuntimeError(f"{label}: invalid parity record {key}")
        if expected:
            raise RuntimeError(f"{label}: missing parity records {expected}")
    return certificate["parity"]


def merge_parity(certificates, before):
    """Combine independently verified arms, never silently replace a record."""
    combined = {}
    for certificate in certificates:
        names = set(certificate["arms"])
        if not names or not names <= set(before):
            raise RuntimeError("unexpected parity certificate arm set")
        if names & set(combined):
            raise RuntimeError("duplicate parity certificate arm")
        combined.update(validate_parity(certificate, {label: before[label] for label in names}))
    if set(combined) != set(before):
        raise RuntimeError(f"missing parity certificates: {set(before) - set(combined)}")
    return combined


def paired_summary(records, labels):
    """Compare matching repetition blocks, not just independent minima.

    Each ratio is candidate / reference elapsed time (lower is better).
    This is descriptive evidence, not an automatic acceptance decision.
    """
    blocks = {}
    for record in records:
        key = (record["row"], record["rep"])
        block = blocks.setdefault(key, {})
        label = record["arm"]
        if label in block or label not in labels or record["ns_per_iter"] <= 0:
            raise RuntimeError(f"invalid or duplicate timing sample: {key}/{label}")
        block[label] = record["ns_per_iter"]
    if any(set(block) != set(labels) for block in blocks.values()):
        raise RuntimeError("incomplete paired timing block")
    result = {}
    for row in ROWS:
        pairs = [(reference, candidate) for reference, candidate in
                 [("base", "layout"), ("base", "rif"), ("base", "previous"),
                  ("layout", "rif"), ("previous", "rif")]
                 if reference in labels and candidate in labels]
        group = [block for (r, _), block in sorted(blocks.items()) if r == row]
        result[row] = {}
        if not group:
            raise RuntimeError(f"missing timing blocks for {row}")
        for reference, candidate in pairs:
            ratios = [block[candidate] / block[reference] for block in group]
            result[row][f"{candidate}_vs_{reference}"] = {
                "ratios": ratios, "median_ratio": statistics.median(ratios),
                "min_ratio": min(ratios), "max_ratio": max(ratios),
                "faster_pairs": sum(r < 1 for r in ratios),
                "slower_pairs": sum(r > 1 for r in ratios),
                "equal_pairs": sum(r == 1 for r in ratios), "pairs": len(ratios),
            }
    return result


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--arm", action="append", required=True, metavar="LABEL=CHECKOUT")
    ap.add_argument("--workload-root", action="append", default=[], metavar="LABEL=CHECKOUT", help="original build checkout for a relocated binary; workload source trees must match")
    ap.add_argument("--output", type=Path, required=True)
    ap.add_argument("--reps", type=int, default=6, help="even count; each sample is an Archon measured window")
    mode = ap.add_mutually_exclusive_group()
    mode.add_argument("--smoke", action="store_true")
    mode.add_argument("--verify-only", action="store_true", help="run full parity suites without timing or load gates")
    ap.add_argument("--parity-evidence", type=Path, action="append", help="fingerprint-bound certificate from --verify-only; repeat for disjoint arms; required for timing")
    args = ap.parse_args()
    arms = {}
    for spec in args.arm:
        label, root = spec.split("=", 1)
        if not label or label in arms:
            ap.error(f"invalid/duplicate arm {label!r}")
        arms[label] = Path(root).resolve()
    workloads = dict(arms)
    for spec in args.workload_root:
        label, root = spec.split("=", 1)
        if label not in arms:
            ap.error(f"unknown workload arm {label!r}")
        workloads[label] = Path(root).resolve()
    if not (args.smoke or args.verify_only) and (set(arms) != {"base", "layout", "rif", "previous"} or args.reps < 4 or args.reps % 2):
        ap.error("acceptance requires four named arms (base, layout, rif, previous) and even reps >= 4")
    if args.output.exists():
        ap.error("refusing to overwrite prior evidence")
    if not (args.smoke or args.verify_only):
        if not args.parity_evidence:
            ap.error("acceptance requires --parity-evidence from an independent --verify-only run")
        quiet_check("preflight")
    before = {label: provenance(root, workloads[label]) for label, root in arms.items()}
    if any(p["control_sha256"] != next(iter(before.values()))["control_sha256"] for p in before.values()):
        raise RuntimeError("control source differs across arms")
    if any(p["source_tree"] != next(iter(before.values()))["source_tree"] for p in before.values()):
        raise RuntimeError("Ecom/dependency source trees differ across arms")
    if {"base", "layout"} <= set(before) and before["base"]["revision"] != before["layout"]["revision"]:
        raise RuntimeError("layout control must use exactly the baseline source revision")
    if not args.smoke and len({p["archon_sha256"] for p in before.values()}) != len(arms):
        raise RuntimeError("acceptance requires distinct binaries")
    if args.smoke or args.verify_only:
        parity = {}
        for label, root in arms.items():
            workload = workloads[label]
            cases = [(ROWS["genericDispatchControl"], "genericDispatchControlParity", 1)]
            if not args.smoke:
                # The timed Ecom entries discard their results. Independently verify
                # all registered Ecom library tests, including fiscal/pricing parity.
                cases.append((ROWS["pricingEnterpriseBatch"], None, 84))
            parity[label] = []
            for manifest, case, expected_passed in cases:
                cmd = [str(root / "target/release/archon"), "test", "--toolchain", str(toolchain_root(root)),
                       "--manifest-path", str(workload / manifest), "--lib", "--offline"]
                if case:
                    cmd.extend(["--filter", case])
                stdout, stderr = run(workload, cmd)
                if not re.search(rf"\b{expected_passed} passed, 0 failed, 0 skipped,", stdout):
                    raise RuntimeError(f"{root}: parity suite not executed successfully\n{stdout}\n{stderr}")
                parity[label].append({"manifest": manifest, "filter": case, "stdout": stdout, "stderr": stderr})
                print(f"{label}: {manifest}: {expected_passed} tests passed", flush=True)
        if args.verify_only:
            assert_same_provenance(before, {label: provenance(root, workloads[label]) for label, root in arms.items()})
            args.output.write_text(json.dumps({"mode": "parity_only", "arms": before, "parity": parity}, indent=2) + "\n")
            print(f"Parity certificate: {args.output}", flush=True)
            return
    else:
        parity = merge_parity([json.loads(path.read_text()) for path in args.parity_evidence], before)
    records = []
    expected = {}
    labels = list(arms)
    for row in ROWS:
        for rep in range(1 if args.smoke else args.reps):
            # Alternate and rotate order to balance positions across samples.
            shift = (rep // 2) % len(labels)
            order = labels[shift:] + labels[:shift]
            if rep % 2:
                order = list(reversed(order))
            for label in order:
                load = os.getloadavg()[0] if args.smoke else quiet_check(f"{row}/{rep}/{label}")
                record = bench(arms[label], workloads[label], row)
                after_load = os.getloadavg()[0] if args.smoke else quiet_check(f"{row}/{rep}/{label}/after")
                identity = (record["name"], record["test_id"], record["warmup"], record["measured"])
                if row in expected and expected[row] != identity:
                    raise RuntimeError(f"benchmark identity/window mismatch for {row}: {identity} != {expected[row]}")
                expected[row] = identity
                records.append({**record, "row": row, "arm": label, "rep": rep, "load1": load, "load1_after": after_load, "order": order})
    if not args.smoke:
        quiet_check("post-run")
    after = {label: provenance(root, workloads[label]) for label, root in arms.items()}
    assert_same_provenance(before, after)
    summary = {}
    for row in ROWS:
        summary[row] = {}
        for label in arms:
            samples = [r["ns_per_iter"] for r in records if r["row"] == row and r["arm"] == label]
            summary[row][label] = {"median": statistics.median(samples), "min": min(samples), "max": max(samples)}
    args.output.write_text(json.dumps({"mode": "smoke_not_timing_evidence" if args.smoke else "quiet_comparison",
                                      "arms": before, "parity": parity, "samples": records, "summary": summary,
                                      "paired_summary": paired_summary(records, labels)}, indent=2) + "\n")
    print(f"{'SMOKE ONLY' if args.smoke else 'Quiet comparison'}: {args.output}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError) as error:
        sys.exit(str(error))
