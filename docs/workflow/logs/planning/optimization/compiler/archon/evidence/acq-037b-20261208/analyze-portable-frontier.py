"""Summarize ACQ-037 B.1 selected Ecom portable-frontier qualification."""
import json
import re
from collections import Counter
from pathlib import Path

root = Path(__file__).resolve().parent
frontiers = json.loads((root / "exact-native-frontiers.json").read_text())
runs = {}
all_families = set()

for run_name, callables in frontiers.items():
    run_count = 0
    family_counts = Counter()
    final_rows = {}
    for callable_key, rows in callables.items():
        row = rows[-1]
        final_rows[callable_key] = len(row["edges"])
        run_count += len(row["edges"])
        for edge in row["edges"]:
            match = re.match(r"([A-Za-z0-9_]+)\(", edge)
            if not match:
                raise AssertionError(f"unrecognized query key: {edge}")
            family_counts[match.group(1)] += 1
    all_families.update(family_counts)
    runs[run_name] = {
        "occurrences": run_count,
        "families": len(family_counts),
        "family_counts": dict(sorted(family_counts.items())),
        "callables": final_rows,
    }

comparison = json.loads((root / "frontier-comparison.json").read_text())["after"]
lost = sum(len(row["removed"]) for row in comparison.values())
added = sum(len(row["added"]) for row in comparison.values())
changed = sum(len(row["changed"]) for row in comparison.values())

probe = {}
for log in sorted((root / "ecom").glob("*build.stderr.log")):
    rows = []
    for line in log.read_text().splitlines():
        if not line.startswith("ACQ035C "):
            continue
        fields = dict(re.findall(r"(frontier_equal|frontier_rows|frontier_families)=([^ ]+)", line))
        rows.append(fields)
    probe[log.name] = rows

summary = {
    "runs": runs,
    "selected_family_union": sorted(all_families),
    "selected_family_count": len(all_families),
    "lost_observations_cold_to_edit": lost,
    "added_observations_cold_to_edit": added,
    "changed_observations_cold_to_edit": changed,
    "probe": probe,
}
(root / "portable-frontier-comparison.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(summary, indent=2))
