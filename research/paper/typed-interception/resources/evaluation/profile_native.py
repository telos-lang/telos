#!/usr/bin/env python3
"""Sample the steady-state mediated workload on macOS; no rebuilt VM required."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--compiler", type=Path, default=ROOT / "target/debug/telos-before-typed-lowering")
    p.add_argument("--universe", type=Path, default=ROOT / "artifacts/universe.telosc")
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--seconds", type=int, default=3)
    p.add_argument("--native-count", type=int, default=500)
    p.add_argument("--typed-count", type=int, default=24000)
    p.add_argument("--modes", nargs="+", choices=["typed-replication", "native-transform"], default=["typed-replication", "native-transform"])
    args = p.parse_args()
    if min(args.seconds, args.native_count, args.typed_count) < 1:
        p.error("counts must be positive")
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    compiler, universe = args.compiler.resolve(), args.universe.resolve()
    src = HERE.parent / "telos/aegis/src"
    workload = HERE / "workloads/mediated.telos"
    files = [compiler, universe, workload, Path(__file__), *[x for x in src.rglob("*") if x.is_file()]]
    hashes = {str(x): digest(x) for x in sorted(set(files))}
    env = dict(os.environ, TELOS_UNIVERSE_ARTIFACT_STRICT="1")
    report = {"input_sha256": hashes, "sampling_seconds": args.seconds, "interval_ms": 1, "modes": {}, "errors": {}}

    def run(command, log):
        r = subprocess.run([str(x) for x in command], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=180)
        log.write_text(r.stdout)
        if r.returncode:
            raise RuntimeError(f"{log.name}: exit {r.returncode}")

    for mode in args.modes:
        try:
            count = args.native_count if mode == "native-transform" else args.typed_count
            with tempfile.TemporaryDirectory(prefix="aegis-profile-") as temp:
                root = Path(temp)
                package = root / "src"
                shutil.copytree(src, package)
                source = workload.read_text().split("let n = 1234567", 1)[0]
                marker = '  let started = SystemClock.instance.now'
                assert source.count(marker) == 1
                # Marker lies after setup, immediately before the measured loop.
                source = source.replace(marker, '  if report { System.print("PROFILE_READY") }\n' + marker)
                source += f'\nmeasure("{mode}", 20, false)\nmeasure("{mode}", {count}, true)\n'
                (package / "main.telos").write_text(source)
                (out / f"{mode}.telos").write_text(source)
                common = ["--package-root", package, "--name", "aegis", "--version", "0.1.0", "--entry", "main", "--universe", universe]
                run([compiler, "check", *common], out / f"{mode}-check.log")
                artifact = root / "aegis.telosc"
                run([compiler, "compile", *common, "--output", artifact, "--state", root / "state"], out / f"{mode}-build.log")
                log = out / f"{mode}-run.log"
                profile = out / f"{mode}-sample.txt"
                with log.open("wb") as stream:
                    process = subprocess.Popen([str(compiler), "run", "--universe", str(universe), str(artifact)], env=env, stdout=stream, stderr=subprocess.STDOUT)
                    try:
                        deadline = time.monotonic() + 90
                        while b"PROFILE_READY" not in log.read_bytes():
                            if process.poll() is not None or time.monotonic() >= deadline:
                                raise RuntimeError("workload did not reach steady-state marker")
                            time.sleep(0.02)
                        t = time.monotonic()
                        run(["/usr/bin/sample", str(process.pid), args.seconds, 1, "-file", profile], out / f"{mode}-sampler.log")
                        sampling_wall = time.monotonic() - t
                        if process.poll() is not None:
                            raise RuntimeError("workload ended during sample; increase count")
                        if process.wait(timeout=180) != 0:
                            raise RuntimeError("workload failed after sampling")
                    finally:
                        if process.poll() is None:
                            process.terminate()
                            try:
                                process.wait(timeout=5)
                            except subprocess.TimeoutExpired:
                                process.kill()
                                process.wait()
                lines = log.read_text().splitlines()
                idx = lines.index("RESULT " + mode)
                n, ns, checksum, a, b = map(int, lines[idx+1:idx+6])
                if (n, checksum, a, b) != (count, 16*count + 2*(count//2), count, count):
                    raise RuntimeError("incorrect measured work")
                report["modes"][mode] = {"operations": n, "checksum": checksum, "worker_calls": [a,b], "instrumented_ns": ns, "sampling_wall_seconds": sampling_wall, "profile": profile.name}
        except (OSError, ValueError, RuntimeError, subprocess.TimeoutExpired) as e:
            report["errors"][mode] = str(e)
    report["changed_inputs"] = [x for x, h in hashes.items() if digest(Path(x)) != h]
    (out / "results.json").write_text(json.dumps(report, indent=2)+"\n")
    print(json.dumps({"modes": report["modes"], "errors": report["errors"], "changed_inputs": report["changed_inputs"]}, indent=2))
    return int(bool(report["errors"] or report["changed_inputs"]))


if __name__ == "__main__":
    raise SystemExit(main())
