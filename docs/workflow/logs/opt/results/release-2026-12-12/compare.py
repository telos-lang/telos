"""Compare release correctness across builds with common inputs and toolchain."""
import json
from pathlib import Path

root = Path(__file__).resolve().parent
a, b = (json.loads((root / run / "samples.json").read_text())
        for run in ("release-matrix", "repeat-matrix"))
assert a["completed"] and b["completed"]
for data, record in ((a, "release-binary.sha256"), (b, "final-binary.sha256")):
    digest = (root / record).read_text().split()[0]
    assert data["binary"] == digest, record
    print(record, digest)
assert a["binary"] != b["binary"]
print("Different executables. No controlled timing comparison.")
for key in ("definition", "universe", "inputs", "edits", "compiler_only", "detailed", "exercise"):
    assert a[key] == b[key], key
assert len(a["samples"]) == len(b["samples"]) == 82
for x, y in zip(a["samples"], b["samples"]):
    for key in ("name", "action", "exit", "artifacts"):
        assert x[key] == y[key], (x["name"], key)
print("Matched command states, exits and dependency artifacts", len(a["samples"]))
by_name = {r["name"]: r for r in b["samples"]}
for name in b["inputs"]:
    row = by_name[name + "-build"]
    if row["exit"]:
        continue
    assert row["outputs"] and not any(by_name[name + "-" + op]["outputs"] for op in ("cold", "warm"))
    for suffix in ("exact", "after-build", "edit", "invalid", "revert"):
        other = by_name[name + "-" + suffix]
        assert row["outputs"] == other["outputs"], (name, suffix)
        assert row["artifacts"] == other["artifacts"], (name, suffix)
    print(name, row["outputs"])
