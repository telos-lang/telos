"""Report individual initial costs and steady-state ranges separately."""
from pathlib import Path
import json
import statistics
import sys

here = Path(__file__).resolve().parent
data = json.loads((here / sys.argv[1] / "samples.json").read_text())
assert data["completed"] and len(data["runs"]) == 8
for package in ("ecom", "measure"):
    for mode in ("retained", "ordinary"):
        runs = [row for row in data["runs"] if row["package"] == package and row["mode"] == mode]
        assert [r["session"] for r in runs] == [1, 2]
        def times(step):
            return [[sample["ns"] / 1e6 for sample in run["samples"] if sample["step"] == step] for run in runs]
        print(package, mode, "process peak RSS MiB", [round(r["rss_bytes"] / 2**20, 1) for r in runs])
        for label, group in [("setup", times("setup")), ("first", times("first")), ("exact", times("exact")),
                             ("first edit", [t[:1] for t in times("edit")]), ("later edit", [t[1:] for t in times("edit")]),
                             ("edited exact", times("edited-exact")), ("revert", times("revert")), ("teardown", times("teardown"))]:
            values = sum(group, [])
            med = statistics.median(values)
            mad = statistics.median(abs(t - med) for t in values)
            print(f"{label:14s} n={len(values)} median={med:.3f} MAD={mad:.3f} range={min(values):.3f}..{max(values):.3f} ms")

print("Within-session paired differences, ordinary minus retained, in ms")
for package in ("ecom", "measure"):
    for session in (1, 2):
        arms = {r["mode"]: r["samples"] for r in data["runs"] if r["package"] == package and r["session"] == session}
        a, b = arms["ordinary"], arms["retained"]
        assert len(a) == len(b) == 3 + 4 * data["rounds"]
        print(package, session, "setup plus first", *(round(sum(t["ns"] for t in arm[:2])/1e6, 3) for arm in (a, b)))
        for step in ["exact", "edit", "edited-exact", "revert"]:
            delta = [(x["ns"] - y["ns"]) / 1e6 for x,y in zip(a,b) if x["step"] == y["step"] == step]
            assert len(delta) == data["rounds"]
            if step == "edit":
                print("first edit", round(delta[0], 3))
                delta = delta[1:]
            med = statistics.median(delta)
            mad = statistics.median(abs(d - med) for d in delta)
            print(step, f"n={len(delta)} median={med:.3f} MAD={mad:.3f} range={min(delta):.3f}..{max(delta):.3f}")
