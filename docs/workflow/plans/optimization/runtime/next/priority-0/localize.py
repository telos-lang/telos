"""One untimed control for the projection issue. Retain the other 38 modules unchanged."""
import os
from hashlib import sha256
import csv
from pathlib import Path
import shutil
import subprocess
import time

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
root = target.parent / "guests"
src = root / "examples/ecom"
dest = root / "examples/without-reports"
(dest / "src").mkdir(parents=True)
for name in ("Archon.lock", "Archon.toml"):
    shutil.copy2(src / name, dest / name)
for file in sorted((src / "src").glob("*.telos")):
    if file.name not in (".telos", "report_packs.telos"):
        shutil.copy2(file, dest / "src" / file.name)
lines = (src / "src/.telos").read_text().splitlines(keepends=True)
assert len([s for s in lines if ".report_packs" in s]) == 2
(dest / "src/.telos").write_text("".join(s for s in lines if ".report_packs" not in s))
with Path(__file__).with_name("without-reports-inputs.csv").open("w") as f:
    writer = csv.writer(f, lineterminator="\n")
    writer.writerow(("path", "sha256"))
    for p in sorted([dest / "Archon.toml", dest / "Archon.lock", *(dest / "src").glob("*")]):
        if p.is_file():
            writer.writerow((p.relative_to(root), sha256(p.read_bytes()).hexdigest()))
cmd = [str(target / "archon-time"), "bench", "--toolchain", str(root),
       "--manifest-path", str(dest / "Archon.toml"), "--lib", "--offline", "--timeout", "0",
       "--filter", "pricingEnterpriseBatch"]
print(" ".join(cmd), flush=True)
t = time.monotonic()
p = subprocess.run(cmd, cwd=root, env={**os.environ, "ARCHON_BENCH_CONTROL": "supervised"})
print("exit", p.returncode, "wall seconds", time.monotonic() - t)
raise SystemExit(p.returncode)
