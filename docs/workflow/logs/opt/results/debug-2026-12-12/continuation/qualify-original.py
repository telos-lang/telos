"""Run from the optimization checkout with the Archon binary and an output directory."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time

repo = Path.cwd()
sys.path.insert(0, str(repo / "scripts"))
from archon_check_benchmark import copy_package_closure, clear_package_state, sha256

parser = argparse.ArgumentParser()
parser.add_argument("binary", type=Path)
parser.add_argument("out", type=Path)
parser.add_argument("packages", nargs="+")
parser.add_argument("--detailed", action="store_true")
parser.add_argument("--exercise", action="store_true")
parser.add_argument("--compiler-only", action="store_true")
args = parser.parse_args()
out = args.out.resolve()
out.mkdir(parents=True, exist_ok=False)
binary = args.binary.resolve()
results = dict(binary=sha256(binary), universe=sha256(repo/"artifacts/universe.telosc"),
               definition=sha256(repo/"toolchain.toml"), compiler_only=args.compiler_only, samples=[])
env = {k: v for k, v in os.environ.items() if not k.startswith(("TELOS_", "ARCHON_"))}
env.update(RUST_MIN_STACK="33554432", TELOS_UNIVERSE_ARTIFACT_STRICT="1")
if args.compiler_only:
    env["TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS"] = "1"


def run(name, action="check"):
    cmd = ["/usr/bin/time", "-l", str(binary)]
    report = root / "perf.json"
    if args.detailed:
        report.unlink(missing_ok=True)
        cmd.extend(["--perf-report", str(report), "--perf-level", "detailed", "--perf-run-id", name])
    cmd.extend([action, "--manifest-path", str(source / manifest), "--toolchain", str(toolchain),
                "--target-dir", str(root / "target"), "--offline", "--plain"])
    start = time.perf_counter()
    proc = subprocess.run(cmd, cwd=source, env=env, capture_output=True, text=True)
    elapsed = (time.perf_counter() - start) * 1000
    (out / (name + ".txt")).write_text(proc.stdout + "\n" + proc.stderr)
    rss = re.search(r"(\d+)\s+maximum resident set size", proc.stderr)
    artifacts = {str(p.relative_to(source)): sha256(p) for path in sorted(copied)
                 for p in (source/path/".telos/build").rglob("*.telosc")}
    sample = dict(name=name, action=action, exit=proc.returncode, wall_ms=round(elapsed, 3),
                  rss_bytes=int(rss[1]) if rss else None, artifacts=artifacts)
    if args.detailed and report.exists():
        spans = json.loads(report.read_text())["spans"]
        sample["decode"] = [s.get("tags", {}) for s in spans if s["phase"] == "artifact.admission.decode"]
        sample["phases"] = {phase: [len(values), round(sum(values) / 1e6, 3)]
                            for phase in ("package.vm_create", "callable_body.checker", "callable_body.post_checker",
                                          "artifact.admission.decode", "artifact.admission.semantic_generation")
                            for values in [[s["duration_ns"] for s in spans if s["phase"] == phase]]}
    results["samples"].append(sample)
    (out / "samples.json").write_text(json.dumps(results, indent=2) + "\n")
    print(name, proc.returncode, sample["wall_ms"], sample.get("phases", ""), flush=True)
    return proc.returncode == 0


for package in args.packages:
    with tempfile.TemporaryDirectory(prefix="telos-opt-") as temp:
        root = Path(temp)
        toolchain = root / "toolchain"
        (toolchain / "artifacts").mkdir(parents=True)
        for path in ("toolchain.toml", "artifacts/universe.telosc"):
            shutil.copy2(repo / path, toolchain / path)
        env.update(ARCHON_TOOLCHAIN=str(toolchain), TELOS_UNIVERSE_ARTIFACT=str(toolchain/"artifacts/universe.telosc"))
        source = root / "source"
        copied = set()
        manifest = "examples/ecom/Archon.toml" if package in ("ecom", "control") else f"packages/{package}/Archon.toml"
        copy_package_closure(repo, source, manifest, copied, include_state=False)
        src = (source / manifest).parent / "src"
        if package == "control":
            shutil.rmtree(src)
            src.mkdir()
            (src/".telos").write_text("expose .main\n")
            (src/"main.telos").write_text("export value\nlet value = 1\n")
        inventory = {str(p.relative_to(source)): sha256(p) for p in sorted(source.rglob("*")) if p.is_file()}
        results.setdefault("inputs", {})[package] = hashlib.sha256(json.dumps(inventory, sort_keys=True).encode()).hexdigest()
        if not run(package+"-cold"):
            continue
        run(package+"-warm")
        if args.exercise:
            if run(package+"-build", "build"):
                run(package+"-exact", "build")
                run(package+"-after-build")
            if package == "control":
                f = src/"main.telos"
                original = f.read_bytes()
                for label, content in (("edit", original.replace(b"1", b"2")), ("invalid", original + b"let =\n"), ("revert", original)):
                    f.write_bytes(content)
                    run(package+"-"+label)
                clear_package_state(source, copied)
                shutil.rmtree(root/"target", ignore_errors=True)
                run(package+"-cold-repeat")
        assert sha256(toolchain/"artifacts/universe.telosc") == results["universe"]
assert sha256(binary) == results["binary"]
