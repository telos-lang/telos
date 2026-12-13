"""Check continuity against the second observer-disabled Archon matrix."""
import json
from pathlib import Path

here = Path(__file__).resolve().parent
base = here.parent
a = json.loads((base / "repeat-matrix/samples.json").read_text())
b = json.loads((here / "matrix/samples.json").read_text())
for run, checksum in ((a, base / "final-binary.sha256"), (b, here / "binary.sha256")):
    assert run["completed"] and run["exercise"] and not run["compiler_only"] and not run["detailed"]
    assert run["binary"] == checksum.read_text().split()[0]
    print("verified", run["binary"])
for key in ("definition", "universe", "inputs", "edits"):
    assert a[key] == b[key], key
assert len(a["samples"]) == len(b["samples"]) == 82
for previous, current in zip(a["samples"], b["samples"]):
    for key in ("name", "action", "exit", "artifacts", "outputs"):
        assert previous[key] == current[key], (previous["name"], key)
print("82 matching commands, actions, exits, dependency inventories and root outputs")
findings = (here / "review.txt").read_text().splitlines()
assert "findings 9" in findings and sum(line.endswith("diagnostic=True") for line in findings) == 9
assert sum(line.endswith("standalone identical True") for line in findings) == 3
print("All nine source failures match reference diagnostics. Three standalone artifacts match Ecom.")
