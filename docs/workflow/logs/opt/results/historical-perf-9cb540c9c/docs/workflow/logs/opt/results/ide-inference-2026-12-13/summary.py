"""Validate the shared inputs and print phase medians across the paired runs."""

import json
import math
from pathlib import Path
from statistics import median

root = Path(__file__).resolve().parent / "evidence"
binaries = {}
for case in ("leaf", "siblings", "rational", "semver"):
    control = None
    for stage, a, b in [
        ("queue", "original", "scheduled"),
        ("reuse", "scheduled", "combined"),
        ("final", "original", "combined"),
    ]:
        if case == "semver" and stage == "queue":
            continue
        for side, variant in [("baseline", a), ("candidate", b)]:
            docs = [
                json.loads((root / stage / f"{case}-{side}-{n}.json").read_text())
                for n in (1, 2)
            ]
            for d in docs:
                assert d["completed"] and not d["returncode"]
                assert binaries.setdefault(variant, d["binary"]) == d["binary"]
                keys = (
                    d["inventory"],
                    d["fixture"],
                    [(s["version"], s["text_sha"], s["label"]) for s in d["samples"]],
                )
                control = control or keys
                assert keys == control
                for s in d["samples"]:
                    assert s["label"] == s["expected"]
                    assert not any(
                        e == "diagnostics" and info[1] for _, e, info in s["events"]
                    )
            rows = [s for d in docs for s in d["samples"][2:-1]]
            assert len(rows) == 30
            starts = [
                next(ms for ms, e, _ in s["events"] if e == "semantic.batch.started")
                for s in rows
            ]
            walls = sorted(s["wall_ms"] for s in rows)
            print(
                case,
                stage,
                variant,
                "median p95 pre-batch batch-to-refresh post-refresh burst1 burst2 process_cpu_s1 process_cpu_s2",
                *(
                    round(n, 2)
                    for n in [
                        median(walls),
                        walls[math.ceil(0.95 * len(walls)) - 1],
                        median(starts),
                        median(
                            s["refresh_ms"] - t
                            for s, t in zip(rows, starts, strict=True)
                        ),
                        median(s["after_refresh_ms"] for s in rows),
                        *[d["samples"][-1]["wall_ms"] for d in docs],
                        *[d["process_cpu_s"] for d in docs],
                    ]
                ),
            )
assert len(set(binaries.values())) == 3
print(binaries)
