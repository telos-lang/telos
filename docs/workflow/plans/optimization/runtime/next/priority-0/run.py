"""Serial Archon driver. Each JSONL record is one process, including failures."""
import csv
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

OUT = Path(__file__).resolve().parent
BIN = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
ROOT = BIN.parent / os.environ.get("GUEST_ROOT", "guests")
CONTROL = "genericDispatchControl"
GUESTS = [CONTROL, "signedFiscalRoundingBatch", "pricingEnterpriseBatch", "pricingStressBatch"]
SUP, FREE = "supervised", "unrestricted"
BENCH = re.compile(r"^\s*BENCH (.+): (\d+) ns/iter \((\d+) measured, (\d+) warmup, (\d+) ns total\) \[([0-9a-fA-F]{32})\]$", re.M)
POLICY = re.compile(r"^BENCH_CONTROL (\w+) (\w+)$", re.M)
all_ids = {}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inventory(stage):
    # Lock updates belong to the scratch copies. Do not silently accept any
    # source, manifest or Universe change between diagnostic and timing runs.
    for inputs in ("guest-inputs.csv", "stress-inputs.csv", "stress-parity-inputs.csv", "without-reports-inputs.csv"):
        for entry in csv.DictReader((OUT / inputs).open()):
            if not entry["path"].endswith("Archon.lock"):
                assert digest(ROOT / entry["path"]) == entry["sha256"], entry
    artifacts = {str(p.relative_to(ROOT)): digest(p) for p in sorted(ROOT.rglob("*"))
                 if p.is_file() and (p.name == "Archon.lock" or p.suffix == ".telosc")}
    (OUT / f"artifacts-{stage}.json").write_text(json.dumps(artifacts, indent=2) + "\n")


def run(stage, row, mode, policy, pair=0, position=0, timeout=0, test=False):
    binary = BIN / ("archon-" + mode)
    package = "benchmarks/vm/rif-layout-control" if row == CONTROL else "examples/without-reports"
    if stage == "test" and row != CONTROL:
        package = "examples/stress"
    if stage == "parity":
        package = "examples/stress-parity"
    cmd = [str(binary), "test" if test else "bench", "--toolchain", str(ROOT),
           "--manifest-path", str(ROOT / package / "Archon.toml"), "--lib", "--offline",
           "--color", "never", "--timeout", str(timeout)]
    if not test:
        cmd += ["--filter", row]
    env = os.environ.copy()
    env.pop("ARCHON_BENCH_CONTROL", None)
    if policy:
        env["ARCHON_BENCH_CONTROL"] = policy
    env["TELOS_UNIVERSE_ARTIFACT_STRICT"] = "1"
    event = dict(stage=stage, row=row, mode=mode, policy=policy, pair=pair, position=position,
                 binary=digest(binary), cmd=cmd, load=os.getloadavg(), start=datetime.now(timezone.utc).isoformat())
    t0 = time.monotonic_ns()
    try:
        try:
            result = subprocess.run(cmd, capture_output=True, text=True, env=env, cwd=ROOT, timeout=360)
        except subprocess.TimeoutExpired as error:
            event.update(timeout=True, stdout=(error.stdout or b"").decode(errors="replace"),
                         stderr=(error.stderr or b"").decode(errors="replace"))
            raise
        event.update(wall_ns=time.monotonic_ns() - t0, status=result.returncode, stdout=result.stdout, stderr=result.stderr)
        result.check_returncode()
        marker = POLICY.findall(result.stderr)
        matches = BENCH.findall(result.stdout)
        if test:
            assert not marker and not matches
        else:
            assert len(matches) == 1, matches
            name, per_iter, measured, warmup, total, test_id = matches[0]
            assert name.endswith(f"::{row}()"), name
            n, w, total = int(measured), int(warmup), int(total)
            assert n >= 5 and w == 3 and total > 0 and total // n == int(per_iter)
            assert marker == ([(policy, test_id)] if policy and not timeout else []), marker
            key = (package, row)
            assert all_ids.setdefault(key, (name, test_id)) == (name, test_id)
            assert ("[runtime-counters-json]" in result.stderr) == (mode == "count")
            assert ("statically-adjacent opcode pairs" in result.stderr) == (mode == "mix")
            event.update(name=name, test_id=test_id, n=n, warmup=w, total_ns=total, ns=total / n)
        if not test:
            artifact = ROOT / package / ".telos/build/debug/dev"
            candidates = list(artifact.rglob("unit-lib-*.telosc"))
            if len(candidates) == 1:
                event["artifact"] = digest(candidates[0])
        event["validated"] = True
    finally:
        with (OUT / f"{stage}.jsonl").open("a") as f:
            print(json.dumps(event, separators=(",", ":")), file=f)
        print(stage, row, mode, policy, pair, position, event.get("validated", False),
              round(event.get("wall_ns", 0) / 1e9, 2), flush=True)
        if not event.get("validated"):
            print(event.get("stdout", "")[-1500:], event.get("stderr", "")[-1500:], flush=True)


def session(stage):
    if (OUT / f"{stage}.jsonl").exists():
        raise RuntimeError("Archive prior records before starting another session")
    inventory(stage + "-before")
    if stage in ("test","suite"):
        for row in GUESTS[:2]:
            run(stage, row, "time", FREE, test=True, timeout=120)
    elif stage == "guards":
        run(stage, CONTROL, "time", FREE, timeout=60)
        run(stage, CONTROL, "time", None)
        for policy in (SUP, FREE):
            run(stage, CONTROL, "time", policy)
    elif stage == "parity":
        for row in GUESTS[1:]:
            for policy in (SUP, FREE):
                run(stage, row, "time", policy)
    elif stage in ("count", "mix"):
        for row in GUESTS:
            for policy in (SUP, FREE):
                run(stage, row, stage, policy)
    elif stage in ("aa", "pairs"):
        for pair in range(1, (2 if stage == "aa" else 10) + 1):
            for i, row in enumerate(GUESTS):
                order = [SUP, SUP] if stage == "aa" else [SUP, FREE]
                if (pair + i) % 2 == 0:
                    order.reverse()
                for position, policy in enumerate(order, start=1):
                    run(stage, row, "time", policy, pair, position)
    else:
        raise ValueError(stage)
    inventory(stage + "-after")


if __name__ == "__main__":
    for stage in sys.argv[1:]:
        session(stage)
