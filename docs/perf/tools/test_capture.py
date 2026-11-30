#!/usr/bin/env python3
"""Non-benchmark smoke tests; temporary evidence is removed after assertions."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

TOOL = Path(__file__).resolve().with_name("capture.py")

with tempfile.TemporaryDirectory(prefix="telos-perf-capture-") as tmp:
    root = Path(tmp)
    def invoke(run_id, code, extra=()):
        return subprocess.run(
            [sys.executable, str(TOOL), "--id", run_id, "--output-root",
             str(root), *extra, "--", sys.executable, "-c", code],
            capture_output=True, text=True)
    def manifest(run_id):
        return json.loads((root / run_id / "metadata.json").read_text())
    r = invoke("success", 'print("ok")', ("--input", str(TOOL)))
    assert r.returncode == 0, r.stderr
    m = manifest("success")
    assert m["status"] == "EXIT_ZERO" and m["wall_seconds"] >= 0
    assert not m["input_identity_changed"]
    assert (root / "success/stdout.log").read_text().strip() == "ok"
    r = invoke("failure", 'import sys; print("failure", file=sys.stderr); sys.exit(7)')
    assert r.returncode == 7 and manifest("failure")["exit_code"] == 7, r.stderr
    assert manifest("failure")["status"] == "EXIT_NONZERO"
    assert (root / "failure/stderr.log").read_text().strip() == "failure"
    r = invoke("timeout", "import time; time.sleep(1)", ("--timeout", "0.05"))
    assert r.returncode == 124 and manifest("timeout")["status"] == "TIMEOUT", r.stderr
    r = invoke("success", "print(1)")
    assert r.returncode == 2 and "already exists" in r.stderr
    assert (root / "success/stdout.log").read_text().strip() == "ok"
    r = invoke("../bad", "print(1)")
    assert r.returncode == 2 and "invalid run ID" in r.stderr
print("PASS: success, nonzero exit, timeout, duplicate ID, unsafe ID")
