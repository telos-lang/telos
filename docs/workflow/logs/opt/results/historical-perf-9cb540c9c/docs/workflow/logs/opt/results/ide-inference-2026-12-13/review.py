"""Review paired release runs, requiring completed and exact answers."""

import json
import math
import sys
from pathlib import Path
from statistics import median

folder = Path(sys.argv[1])


def stats(values):
    return (
        f"{median(values):.2f}/{sorted(values)[math.ceil(0.95 * len(values)) - 1]:.2f}"
    )


def events(sample, name):
    return [ms for ms, event, _ in sample["events"] if event == name]


def batch(sample):
    (started,) = events(sample, "semantic.batch.started")
    assert 0 <= started <= sample["refresh_ms"]
    return started


for case in sys.argv[2:]:
    control = None
    arms = {}
    for arm in ("baseline", "candidate"):
        docs = [
            json.loads((folder / f"{case}-{arm}-{i}.json").read_text()) for i in [1, 2]
        ]
        rows = []
        for d in docs:
            assert d["completed"] and d["returncode"] == 0 and d["package"] == case
            assert d["binary"] == (folder / (arm + ".sha256")).read_text().split()[0]
            samples = d["samples"]
            signature = (
                d["inventory"],
                d["fixture"],
                [(s["version"], s["text_sha"], s["phase"]) for s in samples],
            )
            if control is None:
                control = signature
            assert signature == control
            assert samples[0]["phase"] == "open" and samples[-1]["phase"] == "burst"
            for i, s in enumerate(samples):
                assert s["label"] == s["expected"] == (": Bool" if i % 2 else ": Int")
                if arm == "candidate" or s["phase"] != "burst":
                    assert not events(s, "error") and not events(
                        s, "semantic.batch.error"
                    )
                for _, event, msg in s["events"]:
                    if event == "error":
                        assert (
                            arm == "baseline"
                            and s["phase"] == "burst"
                            and "Semantic(Cancelled)" in msg
                        )
            rows.extend(samples[2:-1])
        assert len(rows) >= 30 and all(s["phase"] == "edit" for s in rows)
        arms[arm] = rows
        print(case, arm, "warm n", len(rows), "median/p95 ms")
        for k, fn in [
            ("wall", lambda s: s["wall_ms"]),
            ("to_start", batch),
            ("start_to_refresh", lambda s: s["refresh_ms"] - batch(s)),
            ("refresh_to_response", lambda s: s["after_refresh_ms"]),
        ]:
            print(" ", k, stats([fn(s) for s in rows]))
        for i, d in enumerate(docs, 1):
            s = d["samples"]
            print(
                "  session",
                i,
                "open, first, warm median, burst ms",
                *(
                    round(x, 2)
                    for x in [
                        s[0]["wall_ms"],
                        s[1]["wall_ms"],
                        median(e["wall_ms"] for e in s[2:-1]),
                        s[-1]["wall_ms"],
                    ]
                ),
                "whole process cpu s",
                round(d["process_cpu_s"], 3),
                "burst started/cancelled/errors",
                *(
                    len(events(s[-1], k))
                    for k in (
                        "semantic.batch.started",
                        "semantic.batch.cancelled",
                        "error",
                    )
                ),
                "nonempty diagnostic messages",
                sum(
                    e == "diagnostics" and v[1] > 0
                    for r in s
                    for _, e, v in r["events"]
                ),
            )
    a, b = [median(s["wall_ms"] for s in v) for v in arms.values()]
    print(
        "median reduction ms", round(a - b, 2), "percent", round(100 * (1 - b / a), 2)
    )
