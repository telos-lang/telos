#!/usr/bin/env python3
"""Matched pilot runner. All timings are in-process; build time is separate."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import tempfile
from time import perf_counter_ns

HERE = Path(__file__).resolve().parent
RESOURCES = HERE.parent
ROOT = HERE.parents[4]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--variant", choices=["typed", "mediated"], default="typed")
    parser.add_argument("--iterations", type=int, default=10000)
    parser.add_argument("--warmup", type=int, default=2000)
    parser.add_argument("--rounds", type=int, default=5)
    parser.add_argument("--processes", type=int, default=3)
    parser.add_argument("--languages", nargs="+", choices=["java", "python", "telos"], default=["java", "python"])
    parser.add_argument("--compiler", type=Path, default=ROOT / "target/debug/telos-before-typed-lowering")
    parser.add_argument("--universe", type=Path, default=ROOT / "artifacts/universe.telosc")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if min(args.iterations, args.warmup, args.rounds, args.processes) < 1:
        parser.error("counts must be positive")
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    env = dict(os.environ)
    env["TELOS_UNIVERSE_ARTIFACT_STRICT"] = "1"
    java_home = env.get("JAVA_HOME")
    java = str(Path(java_home) / "bin/java") if java_home else "java"
    javac = str(Path(java_home) / "bin/javac") if java_home else "javac"
    python = RESOURCES / "python/aegis/.venv/bin/python"
    counts = [str(args.iterations), str(args.warmup), str(args.rounds)]
    modes = {lang: ["direct-pair", "typed-replication"] for lang in args.languages}
    if args.variant == "mediated":
        extra = {"java": "checked-reflective", "python": "checked-dynamic", "telos": "native-transform"}
        for lang in modes:
            modes[lang].append(extra[lang])
    java_class = "Mediated" if args.variant == "mediated" else "Matched"
    workload = "mediated" if args.variant == "mediated" else "matched"
    report = {"parameters": vars(args) | {"output": str(out), "compiler": str(args.compiler), "universe": str(args.universe)},
              "platform": platform.platform(), "machine": platform.machine(),
              "source_hashes": {}, "versions": {}, "build_ns": {}, "samples": [], "errors": {}}
    # Capture the exact source content, including the existing application baselines.
    roots = [HERE / "workloads", RESOURCES / "java/aegis/src", RESOURCES / "python/aegis/src", RESOURCES / "telos/aegis/src"]
    inputs = [p for root in roots for p in root.rglob("*") if p.is_file() and "__pycache__" not in p.parts]
    inputs += [Path(__file__)]
    if "telos" in args.languages:
        inputs += [args.compiler.resolve(), args.universe.resolve()]
    report["source_hashes"] = {str(p): digest(p) for p in sorted(set(inputs))}

    def call(command, label, cwd=None):
        start = perf_counter_ns()
        process = subprocess.run([str(x) for x in command], cwd=cwd, env=env,
                                 text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        elapsed = perf_counter_ns() - start
        (out / (label + ".log")).write_text(process.stdout)
        if process.returncode:
            raise RuntimeError(f"{label}: exit {process.returncode}")
        return process.stdout, elapsed

    with tempfile.TemporaryDirectory(prefix="aegis-bench-") as scratch:
        work = Path(scratch)
        commands = {}
        for language in args.languages:
            try:
                if language == "java":
                    report["versions"][language] = call([java, "-version"], "java-version")[0]
                    sources = sorted((RESOURCES / "java/aegis/src").rglob("*.java"))
                    _, elapsed = call([javac, "--release", "17", "-Xlint:all", "-Werror", "-d", work / "classes", *sources, HERE / f"workloads/{java_class}.java"], "java-build")
                    report["build_ns"][language] = elapsed
                    commands[language] = [java, "-cp", work / "classes", f"aegis.{java_class}", *counts]
                elif language == "python":
                    report["versions"][language] = call([python, "--version"], "python-version")[0]
                    commands[language] = [python, HERE / f"workloads/{workload}.py", *counts]
                else:
                    report["versions"][language] = call([args.compiler, "--version"], "telos-version")[0]
                    package = work / "telos"
                    shutil.copytree(RESOURCES / "telos/aegis/src", package)
                    source = (HERE / f"workloads/{workload}.telos").read_text()
                    for marker, value in zip(("1234567", "1234568", "1234569"), counts):
                        assert source.count(marker) == 1
                        source = source.replace(marker, value)
                    (package / "main.telos").write_text(source)
                    common = ["--package-root", package, "--name", "aegis", "--version", "0.1.0", "--entry", "main", "--universe", args.universe.resolve()]
                    call([args.compiler, "check", *common], "telos-check")
                    artifact = work / "aegis.telosc"
                    _, elapsed = call([args.compiler, "compile", *common, "--output", artifact, "--state", work / "state"], "telos-build")
                    report["build_ns"][language] = elapsed
                    commands[language] = [args.compiler, "run", "--universe", args.universe.resolve(), artifact]
            except (RuntimeError, OSError) as error:
                report["errors"][language] = str(error)
        for proc in range(args.processes):
            order = list(commands)
            if proc % 2:
                order.reverse()
            for language in order:
                if language in report["errors"]:
                    continue
                try:
                    output, wall_ns = call(commands[language], f"{language}-{proc}")
                    rows = []
                    lines = output.splitlines()
                    for index, line in enumerate(lines):
                        if not line.startswith("RESULT "):
                            continue
                        fields = line.split()
                        if len(fields) == 2:
                            fields.extend(lines[index+1:index+6])
                        if len(fields) != 7:
                            raise RuntimeError(f"malformed result: {line}")
                        _, mode, n, ns, checksum, a, b = fields
                        n, ns, checksum, a, b = map(int, (n, ns, checksum, a, b))
                        if mode not in modes[language] or (n, checksum, a, b) != (args.iterations, 16*n + 2*(n//2), n, n) or ns <= 0:
                            raise RuntimeError(f"invalid sample: {line}")
                        rows.append({"language": language, "process": proc, "mode": mode, "n": n, "ns": ns, "ns_per_operation": ns/n, "checksum": checksum, "calls": [a,b], "process_wall_ns": wall_ns})
                    if any(sum(r["mode"] == mode for r in rows) != args.rounds for mode in modes[language]):
                        raise RuntimeError("incorrect number of samples")
                    report["samples"].extend(rows)
                except (RuntimeError, OSError, ValueError) as error:
                    report["errors"][language] = str(error)
        report["summary"] = {}
        for language in commands:
            if language in report["errors"]:
                continue
            summary = {}
            for mode in modes[language]:
                samples = [r["ns_per_operation"] for r in report["samples"] if r["language"] == language and r["mode"] == mode]
                summary[mode] = {"median": statistics.median(samples), "min": min(samples), "max": max(samples), "count": len(samples)}
            summary["ratio"] = summary["typed-replication"]["median"] / summary["direct-pair"]["median"]
            summary["ratios_to_direct"] = {
                mode: summary[mode]["median"] / summary["direct-pair"]["median"]
                for mode in modes[language] if mode != "direct-pair"
            }
            report["summary"][language] = summary
    changed = [name for name, value in report["source_hashes"].items() if digest(Path(name)) != value]
    report["changed_inputs"] = changed
    (out / "results.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"summary": report["summary"], "errors": report["errors"], "changed_inputs": changed}, indent=2))
    return int(bool(report["errors"] or changed))


if __name__ == "__main__":
    raise SystemExit(main())
