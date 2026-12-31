"""Check reset-window invariants and distinguish measured positives from quiet probes."""
from analyze import OUT, ITEMS, SUP, FREE, load, write, json, csv, flatten

events = load("count")
fields = list(csv.DictReader((OUT / "writers.csv").open()))
seen = {r["field"]: [] for r in fields}
profiles = {}
for event in events:
    row, mode, n = event["row"], event["policy"], event["n"]
    [report] = [json.loads(s.split(" ",1)[1]) for s in event["stderr"].splitlines() if s.startswith("[runtime-counters-json] ")]
    assert report["iterations"] == n
    d = {**report["vm"], "heap": report["heap"]}
    for field in seen:
        group, name = field.split(".")
        val = d[group][name]
        if val:
            seen[field].append(row + "/" + mode)
    counts = {k: v/n for k, v in flatten(d)}
    assert counts["frame.source_frame_pushes"] == counts["frame.source_returns"] == sum(s["pushes"] for s in report["sites"]) / n
    assert counts["frame.generated_getter_pushes"] == counts["frame.generated_getter_returns"] == sum(s["pushes"] for s in report["sites"] if s["generated"]) / n
    assert counts["frame.dispatch_iterations"] == counts["safepoint.check_execution_control_entries"]
    assert (counts["safepoint.active_execution_control_entries"] > 0) == (mode == SUP)
    assert counts["frame.transform_heads"] == counts["frame.denied_controller"] + counts["frame.transforms_applied"]
    assert counts["heap.data_allocations"] == sum(d["heap"]["data_descriptor_counts"].values()) / n
    profiles[row,mode] = counts
write("observations.csv","field had_writer positive_windows positive_rows",
      ((f["field"], f["had_writer"], len(seen[f["field"]]), " ".join(seen[f["field"]])) for f in fields))
print("positive in at least one window",sum(bool(v) for v in seen.values()),"of",len(fields))
print("newly wired positives",sum(bool(seen[f["field"]]) for f in fields if f["had_writer"]=="False"))
for row in ITEMS:
    a,b = profiles[row,SUP], profiles[row,FREE]
    for field in ("frame.source_frame_pushes","frame.generated_getter_pushes","send.environment_checks",
                  "send.environment_required","send.ic_hit","send.invoke_total","product.construct_data",
                  "heap.data_allocations","callable.exact_live_family_activation"):
        assert a[field] == b[field]
    skip = a["frame.dispatch_iterations"]-b["frame.dispatch_iterations"]
    assert skip == b["frame.producers_bypassed"] + b["runtime_intrinsic.branch_fusions"]
    print(row, "saved dispatches",skip,"fraction",skip/a["frame.dispatch_iterations"],
          "GC",a["heap.gc_collections"],b["heap.gc_collections"],"site checks",a["frame.getter_shape_checked"])
