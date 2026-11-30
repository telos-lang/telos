#!/usr/bin/env python3
"""Capture one command without certifying its benchmark validity (stdlib only)."""
import argparse
import datetime
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
FLAGS = ("RUSTFLAGS", "RUSTC_WRAPPER", "CARGO_TARGET_DIR",
         "TELOS_UNIVERSE_ARTIFACT", "TELOS_UNIVERSE_STATE",
         "TELOS_UNIVERSE_ARTIFACT_STRICT", "TELOS_PERF_BASELINE_HEAD")

def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()

def output(args):
    try:
        return subprocess.check_output(args, cwd=ROOT, stderr=subprocess.DEVNULL,
                                       timeout=15)
    except (OSError, subprocess.SubprocessError):
        return None

def decoded(data):
    return data.decode("utf-8", errors="replace").strip() if data is not None else None

def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()

def file_identity(path):
    p = Path(path).resolve()
    return {"path": str(p), "bytes": p.stat().st_size, "sha256": digest(p)}

def git_snapshot():
    diff = output(["git", "diff", "--binary", "HEAD", "--"])
    status = output(["git", "status", "--porcelain=v1", "--untracked-files=normal"])
    return {
        "sha": decoded(output(["git", "rev-parse", "HEAD"])),
        "branch": decoded(output(["git", "rev-parse", "--abbrev-ref", "HEAD"])),
        "status": decoded(status),
        "tracked_diff_sha256": hashlib.sha256(diff).hexdigest() if diff is not None else None,
        "dirty": bool(status.strip()) if status is not None else None,
        "note": "Tracked diff hash is not a retained patch; untracked file contents are not hashed."
    }

def load():
    try:
        return list(os.getloadavg())
    except (AttributeError, OSError):
        return None

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--id", required=True, help="Unique, filesystem-safe run ID")
    parser.add_argument("--output-root", type=Path, default=ROOT / "target/perf/workspace")
    parser.add_argument("--input", type=Path, action="append", default=[],
                        help="Hash an explicit input file (binary, artifact, workload); repeatable")
    parser.add_argument("--timeout", type=float, help="Command timeout in seconds")
    parser.add_argument("command", nargs=argparse.REMAINDER)
    a = parser.parse_args()
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,127}", a.id):
        parser.error("invalid run ID")
    if a.timeout is not None and (not 0 < a.timeout < float("inf")):
        parser.error("timeout must be positive and finite")
    command = a.command[1:] if a.command[:1] == ["--"] else a.command
    if not command:
        parser.error("provide a command after --")
    os.chdir(ROOT)
    try:
        inputs = [file_identity(p) for p in a.input]
        executable = shutil.which(command[0])
        identity = file_identity(executable) if executable else None
    except OSError as e:
        parser.error(str(e))
    # Take the first snapshot before creating output; default output is ignored.
    before = git_snapshot()
    if before["sha"] is None:
        parser.error("cannot identify repository revision")
    run = a.output_root.resolve() / a.id
    try:
        run.mkdir(parents=True, exist_ok=False)
    except FileExistsError:
        parser.error("run ID already exists; choose a new ID")
    meta = {
        "schema_version": 1, "run_id": a.id, "captured_at_utc": utc(),
        "command": command, "cwd": str(ROOT), "git_before": before,
        "host": {"platform": platform.platform(), "machine": platform.machine(),
                 "cpu": decoded(output(["sysctl", "-n", "machdep.cpu.brand_string"]))
                        or platform.processor(), "logical_cpus": os.cpu_count()},
        "toolchain": {"rustc": decoded(output(["rustc", "-Vv"])),
                      "cargo": decoded(output(["cargo", "-V"]))},
        "environment": {k: os.environ[k] for k in FLAGS if k in os.environ},
        "executable_before": identity, "inputs_before": inputs,
        "timeout_seconds": a.timeout,
        "metric_scope": "whole command wall time; not per-workload timing or RSS",
        "validity": "unreviewed; correctness and contention gates are external",
        "status": "RUNNING"
    }
    manifest = run / "metadata.json"
    def save():
        tmp = run / "metadata.tmp"
        tmp.write_text(json.dumps(meta, indent=2) + "\n", encoding="utf-8")
        tmp.replace(manifest)
    save()
    meta["load_before"] = load()
    meta["command_started_utc"] = utc()
    start = time.perf_counter()
    rc = None
    error = None
    with (run / "stdout.log").open("wb") as out, (run / "stderr.log").open("wb") as err:
        try:
            result = subprocess.run(command, stdout=out, stderr=err, cwd=ROOT,
                                    timeout=a.timeout)
            rc = result.returncode
            status = "EXIT_ZERO" if rc == 0 else "EXIT_NONZERO"
        except subprocess.TimeoutExpired as e:
            status, error = "TIMEOUT", str(e)
        except KeyboardInterrupt:
            status, error = "INTERRUPTED", "Keyboard interrupt"
        except OSError as e:
            status, error = "LAUNCH_ERROR", str(e)
    elapsed = time.perf_counter() - start
    meta.update(status=status, exit_code=rc, error=error, wall_seconds=elapsed,
                command_finished_utc=utc(), load_after=load(), git_after=git_snapshot())
    def after(path):
        try:
            return file_identity(path)
        except OSError:
            return {"path": str(path), "unavailable": True}
    meta["inputs_after"] = [after(x["path"]) for x in inputs]
    meta["executable_after"] = after(identity["path"]) if identity else None
    meta["tracked_source_changed"] = any(
        meta["git_before"][k] != meta["git_after"][k]
        for k in ("sha", "tracked_diff_sha256"))
    meta["input_identity_changed"] = (meta["inputs_before"] != meta["inputs_after"]
                                      or identity != meta["executable_after"])
    meta["logs"] = {name: file_identity(run / name) for name in ("stdout.log", "stderr.log")}
    save()
    print(f"{status}: {elapsed:.6f} s; evidence: {run}", file=sys.stderr)
    if rc is not None:
        return rc if rc >= 0 else 128 - rc
    return {"TIMEOUT": 124, "INTERRUPTED": 130, "LAUNCH_ERROR": 127}[status]

if __name__ == "__main__":
    sys.exit(main())
