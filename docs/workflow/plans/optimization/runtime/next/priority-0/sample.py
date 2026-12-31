"""Diagnostic-only macOS sample of one stress process. Keep a conservative overlap check."""
import gzip
import json
from pathlib import Path
import subprocess
import sys
import time

from run import BENCH, BIN, OUT, ROOT, digest, os

policy = sys.argv[1]
delay = float(sys.argv[2])
binary = BIN.parent / "archon-symbols"
cmd = [str(binary), "bench", "--toolchain", str(ROOT), "--manifest-path",
       str(ROOT / "examples/without-reports/Archon.toml"), "--lib", "--offline", "--timeout", "0",
       "--filter", "pricingStressBatch"]
env = {**os.environ, "ARCHON_BENCH_CONTROL": policy}
path = OUT / ("sample-" + policy)
process = subprocess.Popen(cmd, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env)
pre = []
for line in process.stderr:
    pre.append(line)
    if line.startswith("BENCH_CONTROL "):
        break
marker = time.monotonic_ns()
assert pre and pre[-1].startswith("BENCH_CONTROL " + policy + " "), pre
time.sleep(delay)
temp = BIN.parent / ("sample-" + policy + ".txt")
a = time.monotonic_ns()
proc = subprocess.run(["sample", str(process.pid), "1", "1", "-file", str(temp)], capture_output=True, text=True)
b = time.monotonic_ns()
stdout, stderr = process.communicate(timeout=180)
end = time.monotonic_ns()
[rec] = BENCH.findall(stdout)
total = int(rec[4])
info = dict(cmd=cmd, sha256=digest(binary), delay=delay, policy=policy, stdout=stdout,
            stderr="".join(pre) + stderr, status=process.returncode, sample_status=proc.returncode,
            sample_stdout=proc.stdout, sample_stderr=proc.stderr,
            start_after_marker_ns=a-marker, finish_after_marker_ns=b-marker, exit_after_marker_ns=end-marker,
            start_margin_ns=a-(end-total), end_margin_ns=marker+total-b)
path.with_suffix(".json").write_text(json.dumps(info, indent=2) + "\n")
if temp.is_file():
    path.with_suffix(".txt.gz").write_bytes(gzip.compress(temp.read_bytes(), mtime=0))
print(info)
