"""Summarize detailed samples without combining overlapping phase times."""
from collections import Counter
from pathlib import Path
import json

root = Path(__file__).resolve().parent

def load(run):
    return json.loads((root / run / "samples.json").read_text())

reference = load("reference-debug")
for run in ("reference-debug", "candidate-debug", "post-fix", "attempts"):
    data = load(run)
    assert data["universe"] == reference["universe"]
    assert data["definition"] == reference["definition"]
    for package, key in data["inputs"].items():
        if package in reference["inputs"]:
            assert key == reference["inputs"][package]
    for row in data["samples"]:
        decodes = row["decode"]
        if decodes:
            outcomes = Counter(d.get("portable_decode", "unindexed") for d in decodes)
            indexed = sum(int(d["bytes"]) for d in decodes if d.get("portable_decode") in ("hit", "miss"))
            compared = sum(int(d["bytes"]) for d in decodes if d.get("portable_decode") == "hit")
            retained = max(int(d.get("retained_charge_bytes", 0)) for d in decodes)
            print(run, row["name"], dict(outcomes), "indexed_bytes", indexed, "equal_bytes", compared,
                  "retained_charge", retained or None, "native", row["phases"]["artifact.admission.semantic_generation"][0],
                  "decode_ms", row["phases"]["artifact.admission.decode"][1], "rss", row["rss_bytes"])
            if run != "reference-debug" and row["name"].endswith("-warm"):
                assert outcomes == {"hit": 4, "miss": 3}
                assert row["phases"]["artifact.admission.semantic_generation"][0] == 7
        if run != "attempts":
            continue
        attempts = json.loads((root / run / (row["name"] + "-attempts.json")).read_text())
        assert len(attempts) == row["phases"]["callable_body.checker"][0]
        later = [r for r in attempts if r["ordinal"] > 1]
        causes = Counter(r["reason"] for r in later)
        families = Counter(r["stale_0"].split("(")[0] for r in later if "stale_0" in r)
        print(row["name"], "checker", len(attempts), "later", len(later),
              "later_ms", round(sum(r["checker_ns"] for r in later) / 1e6, 3),
              "checker_ms", row["phases"]["callable_body.checker"][1],
              "post_ms", row["phases"]["callable_body.post_checker"][1],
              "causes", dict(causes), "first_stale", dict(families))
post = load("post-fix")["samples"]
assert post[0]["artifacts"] and all(r["artifacts"] == post[0]["artifacts"] for r in post)
scan, indexed = load("matched")["samples"]
assert scan["exit"] == indexed["exit"] == 0
assert len(scan["artifacts"]) == 3 and scan["artifacts"] == indexed["artifacts"]
assert scan["sections"] and scan["sections"] == indexed["sections"]
for key in ("metadata_callable_bind_requests", "lowering_binding_occurrence_writes"):
    assert scan["counters"][key] == indexed["counters"][key] > 0
print("matched control", scan["counters"], indexed["counters"], "all three artifacts identical")
