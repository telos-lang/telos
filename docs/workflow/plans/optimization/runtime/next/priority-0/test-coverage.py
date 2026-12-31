"""Combine the measured probes, separate controls and specific test assertions."""
from analyze import OUT, json, csv, write

fields = list(csv.DictReader((OUT / "observations.csv").open()))
tests = {
    "frame.exception_unwinds": "any_raise_clears_an_armed_probe",
    "callable.method_family_activation": "bound_method_family_matches_labeled_setter_without_counting_rhs_as_index",
    "route.route_slot_sorts": "route_miss_reports_the_first_empty_viable_frontier",
    "route.route_predicate_linear_scans": "route_miss_reports_the_first_empty_viable_frontier",
    "bilateral.outcome_fallback": "matching_probe_consumes_decline_and_resumes_at_its_decline_ip",
}
for name in tests.values():
    assert "::" + name + " ... ok" in (OUT / "focused.txt").read_text()
probes = {}
for item in map(json.loads, (OUT / "positive.jsonl").open()):
    if item["status"]:
        print("failed attempt", item["probe"])
        continue
    [rep] = [json.loads(line.split(" ", 1)[1]) for line in item["stderr"].splitlines() if line.startswith("[runtime-counters-json] ")]
    assert "1 passed, 0 failed" in item["stdout"]
    probes[item["probe"]] = (rep["iterations"], {**rep["vm"], "heap": rep["heap"]})
rows = []
for f in fields:
    if f["had_writer"] == "True":
        continue
    field = f["field"]
    group, name = field.split(".")
    controls = [probe + "=" + str(data[group][name]/n) for probe, (n,data) in probes.items() if data[group][name]]
    hit = int(f["positive_windows"]) > 0 or bool(controls) or field in tests
    rows.append((field, f["positive_windows"], " ".join(controls), tests.get(field, ""), hit))
assert len(rows) == 30
print(sum(bool(r[-1]) for r in rows), "positive of 30 new probes")
print("no positive", [r[0] for r in rows if not r[-1]])
write("coverage.csv", "field timing_matrix_positive_windows control_hits_per_iteration assertion positive", rows)
