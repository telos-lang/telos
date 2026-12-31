"""Regenerate comparisons and event tables. Never pool observer and timing windows."""
import csv
import json
from pathlib import Path
import random
import re
from statistics import median
import sys

OUT = Path(__file__).resolve().parent
ITEMS = {"genericDispatchControl": 16384, "signedFiscalRoundingBatch": 10000,
         "pricingEnterpriseBatch": 10000, "pricingStressBatch": 100000}
SUP, FREE = "supervised", "unrestricted"
seed = 20261229
ids = {}
bins = {}
artifacts = {}


def write(name, columns, records):
    with (OUT / name).open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(columns.split())
        writer.writerows(records)


def load(stage):
    rows = [json.loads(line) for line in (OUT / (stage + ".jsonl")).read_text().splitlines()]
    for row in rows:
        assert row.get("validated") and row["stage"] == stage and row["status"] == 0
        if stage in ("aa", "pairs", "count", "mix"):
            assert re.fullmatch(r"[a-f0-9]{64}", row["artifact"])
            assert row["total_ns"] / row["n"] == row["ns"]
            assert row["total_ns"] <= row["wall_ns"]
            assert f'BENCH_CONTROL {row["policy"]} {row["test_id"]}' in row["stderr"].splitlines()
        assert bins.setdefault(row["mode"], row["binary"]) == row["binary"]
        assert len(set(bins.values())) == len(bins)
        if stage in ("aa", "pairs", "count", "mix"):
            scope = ("time" if stage in ("aa", "pairs") else stage, row["row"])
            assert artifacts.setdefault(scope, row["artifact"]) == row["artifact"], scope
        if stage not in ("test", "suite"):
            key = ("parity" if stage == "parity" else "bench", row["row"])
            assert ids.setdefault(key, (row["name"], row["test_id"])) == (row["name"], row["test_id"])
            assert row["warmup"] == 3 and row["n"] >= 5
            assert "1 passed, 0 failed" in row["stdout"]
    return rows


def times():
    rng = random.Random(seed)
    summary, windows = [], []
    for stage, num in (("aa", 2), ("pairs", 10)):
        events = load(stage)
        assert len(events) == num * len(ITEMS) * 2
        for i, (row, items) in enumerate(ITEMS.items()):
            a, b, ratios, other = [], [], [], []
            for pair in range(1, num + 1):
                x, y = [e for e in events if e["row"] == row and e["pair"] == pair]
                assert (x["position"], y["position"]) == (1, 2)
                order = "AA" if stage == "aa" else "AB" if (pair + i) % 2 else "BA"
                left, right = (y, x) if order == "BA" else (x, y)
                assert left["policy"] == SUP and right["policy"] == (SUP if stage == "aa" else FREE)
                assert left["mode"] == right["mode"] == "time"
                a.append(left["ns"])
                b.append(right["ns"])
                ratios.append(b[-1] / a[-1])
                other.extend(e["wall_ns"] - e["total_ns"] for e in (left, right))
                windows.append((stage, row, pair, order, a[-1], b[-1], ratios[-1]))
            lo, hi = "", ""
            if stage == "pairs":
                distribution = sorted(median(rng.choices(ratios, k=num)) for _ in range(20000))
                lo, hi = distribution[499], distribution[19499]
            summary.append((stage, row, num, median(a), median(b), median(a) / items, median(b) / items,
                            median(ratios), min(ratios), max(ratios), lo, hi, sum(r < 1 for r in ratios),
                            sum(r > 1 for r in ratios), median(other)))
    write("windows.csv", "stage row pair order a_ns b_ns b_over_a", windows)
    write("times.csv", "stage row pairs median_a_ns median_b_ns a_ns_item b_ns_item median_ratio min_ratio max_ratio ci_low ci_high b_faster b_slower median_process_outside_window_ns", summary)


def flatten(data, prefix=""):
    for field, val in sorted(data.items()):
        if isinstance(val, dict):
            yield from flatten(val, prefix + field + ".")
        elif isinstance(val, int):
            yield prefix + field, val


def diagnostics():
    labels = {x["after_label"] for x in csv.DictReader((OUT / "labels.csv").open())}
    expected = {x["field"] for x in csv.DictReader((OUT / "writers.csv").open())}
    counts, sites, singles, pairs, reconciled = [], [], [], [], []
    rows = {}
    for stage in ("count", "mix"):
        samples = load(stage)
        assert len(samples) == len(ITEMS) * 2
        for event in samples:
            key = event["row"], event["policy"]
            assert event["mode"] == stage
            assert (stage, key) not in rows
            rows[stage, key] = event
    for row, items in ITEMS.items():
        for policy in (SUP, FREE):
            key = row, policy
            event = rows["count", key]
            [raw] = [s.removeprefix("[runtime-counters-json] ") for s in event["stderr"].splitlines()
                     if s.startswith("[runtime-counters-json] ")]
            data = json.loads(raw)
            n = event["n"]
            assert data["iterations"] == n
            vm, heap = data["vm"], data["heap"]
            fields = dict(flatten({**vm, "heap": heap}))
            reported = {f"{k}.{name}" for k, group in {**vm, "heap": heap}.items() for name in group}
            assert expected <= reported, expected - reported
            assert artifacts["count", row] == artifacts["mix", row]
            if ("time", row) in artifacts:
                assert artifacts["time", row] == artifacts["count", row]
            counts.extend((row, policy, name, val, val / n, val / n / items) for name, val in fields.items())
            f, safe, rif = vm["frame"], vm["safepoint"], vm["runtime_intrinsic"]
            assert (safe["active_execution_control_entries"] > 0) == (policy == SUP)
            assert safe["active_execution_control_entries"] in (0, safe["check_execution_control_entries"])
            assert f["source_frame_pushes"] == f["source_returns"]
            assert f["generated_getter_pushes"] == f["generated_getter_returns"]
            assert f["getter_shape_pushes"] == f["getter_shape_returns"]
            assert f["transform_heads"] == f["denied_controller"] + f["transforms_applied"]
            assert f["dispatch_iterations"] == safe["check_execution_control_entries"]
            assert f["source_frame_pushes"] == sum(x["pushes"] for x in data["sites"])
            assert f["generated_getter_pushes"] == sum(x["pushes"] for x in data["sites"] if x["generated"])
            assert heap["total_allocations"] == sum(heap[x + "_allocations"] for x in ("data", "string", "list", "closure", "other"))
            assert sum(heap["data_descriptor_counts"].values()) == heap["data_allocations"]
            for site in data["sites"]:
                sites.append((row, policy, site["caller"], site["ip"], site["callee"], site["component"],
                              site["generated"], site["pushes"] / n, site["checked"] / n))
            mix = rows["mix", key]
            text = mix["stderr"]
            [total] = re.findall(r"opcode histogram: (\d+) instructions retired", text)
            total = int(total)
            m = mix["n"]
            instructions = re.findall(r"^ *([A-Za-z]\w*) +(\d+) +[\d.]+%$", text, re.M)
            assert len(dict(instructions)) == len(instructions) and sum(int(c) for _, c in instructions) == total
            hist = dict(instructions)
            for op, count in (("GetDataComponent", vm["product"]["get_data_component"]),
                              ("ConstructData", vm["product"]["construct_data"]),
                              ("Return", f["source_returns"])):
                assert int(hist.get(op, 0)) * n == count * m, (key, op, hist.get(op), m, count, n)
            for op, val in instructions:
                assert op in labels
                singles.append((row, policy, op, int(val), int(val) / m, int(val) / total))
            adjacent = re.findall(r"^ *(\w+) -> (\w+) +(\d+) +[\d.]+% of all instrs$", text, re.M)
            assert adjacent
            by_pair = {(a,b): int(c) for a,b,c in adjacent}
            if f["generated_getter_pushes"]:
                for pair in (("GetLocal","GetDataComponent"), ("GetDataComponent","Return")):
                    assert by_pair[pair]*n == f["generated_getter_pushes"]*m, (key,pair)
            for prev, cur, val in adjacent:
                assert prev in labels and cur in labels
                pairs.append((row, policy, prev, cur, int(val), int(val) / m))
            physical = f["dispatch_iterations"]
            remainder = total / m - (physical + f["producers_bypassed"] + rif["branch_fusions"]) / n
            assert remainder == 0, (key, remainder)
            reconciled.append((row, policy, total / m, physical / n, f["producers_bypassed"] / n,
                               rif["branch_fusions"] / n, remainder, (f["source_frame_pushes"] - f["source_returns"]) / n,
                               (f["generated_getter_pushes"] - f["generated_getter_returns"]) / n))
    write("events.csv", "row policy field raw per_iteration per_item", counts)
    write("sites.csv", "row policy caller caller_ip callee component generated pushes_per_iteration checked_per_iteration", sites)
    write("opcodes.csv", "row policy opcode raw per_iteration share", singles)
    write("adjacent.csv", "row policy previous current raw per_iteration", pairs)
    write("reconciliation.csv", "row policy histogram physical producers_bypassed branches_fused unexplained_difference frame_delta generated_delta", reconciled)


if __name__ == "__main__":
    if "times" in sys.argv or len(sys.argv) == 1:
        times()
    if "diagnostics" in sys.argv or len(sys.argv) == 1:
        diagnostics()
    print(len(ids), "matched registrations", bins)
    for row in ITEMS:
        print(row, ids.get(("bench", row)),
              {key[0]: v for key, v in artifacts.items() if key[1] == row})
