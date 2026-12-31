"""Prepare the transitive local source closure without editing any module or validator."""
import csv
from hashlib import sha256
import os
from pathlib import Path
import re
import shutil

out = Path(__file__).resolve().parent
root = Path(os.environ["CARGO_TARGET_DIR"]).resolve().parent / "guests"
for source, target in [("ecom", "stress"), ("parity", "stress-parity")]:
    base = root / "examples" / source
    dst = root / "examples" / target
    (dst / "src").mkdir(parents=True, exist_ok=True)
    for name in ["Archon.toml", "Archon.lock"]:
        shutil.copy2(Path("examples/ecom") / name, dst / name)
    pending, names = ["stress"], set()
    while pending:
        name = pending.pop()
        if name in names:
            continue
        names.add(name)
        path = base / "src" / (name + ".telos")
        shutil.copy2(path, dst / "src")
        pending.extend(re.findall(r"^from \.(\w+) import ", path.read_text(), re.M))
    assert names == {"stress", "policies", "foundation", "catalog", "fiscal"}
    # The root file exposes all 39 modules. Keep the declarations for
    # exactly this closure, in original order, without changing any body.
    lines = (base / "src/.telos").read_text().splitlines(keepends=True)
    (dst / "src/.telos").write_text("".join(line for line in lines
        if not line.startswith(("expose ", "export ")) or line.strip().split(".")[-1] in names))
    with (out / (target + "-inputs.csv")).open("w") as f:
        rows = csv.writer(f, lineterminator="\n")
        rows.writerow(("path", "sha256"))
        for file in sorted([dst / "Archon.toml", dst / "Archon.lock", *[p for p in (dst / "src").rglob("*") if p.is_file()]]):
            rows.writerow((file.relative_to(root), sha256(file.read_bytes()).hexdigest()))
