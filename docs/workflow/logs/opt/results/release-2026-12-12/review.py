"""Check the package matrix, retaining failures and comparing complete diagnostics."""
import json
from pathlib import Path
import re
import sys
from collections import Counter

here = Path(__file__).resolve().parent
debug = here.parent / "debug-2026-12-12/continuation"
matrix = here / (sys.argv[1] if len(sys.argv) > 1 else "release-matrix")

def load(directory):
    return json.loads((directory / "samples.json").read_text())

def diagnostics(directory, label):
    text = (directory / (label + ".txt")).read_text()
    text = re.split(r"(?m)^\s*\d+\.\d+ real\s+", text, maxsplit=1)[0]
    return re.sub(r"/[^\s\[]*/telos-opt-[^/]+/source/", "source/", text.strip())

data = load(matrix)
assert data["completed"] and data["exercise"] and not data["compiler_only"] and not data["detailed"]
expected = "ecom control measure cli testkit hypothesis state weave weave-composable-api telos-parser semver slotmap".split()
assert set(data["inputs"]) == set(expected)
samples = {r["name"]: r for r in data["samples"]}
assert len(samples) == len(data["samples"])
findings = []
for package in expected:
    baseline = debug / ("reference-debug" if package in ("ecom", "control") else "reference-packages")
    reference = load(baseline)
    for field in ("definition", "universe"):
        assert data[field] == reference[field]
    assert data["inputs"][package] == reference["inputs"][package]
    reference_row = next(r for r in reference["samples"] if r["name"] == package + "-cold")
    def row(op):
        return samples[package + "-" + op]
    ops = ["cold", "warm", "build"]
    if row("build")["exit"] == 0:
        ops.extend(["exact", "after-build"])
        if row("exact")["artifacts"] != row("build")["artifacts"]:
            findings.append(package + " exact output mismatch or missing")
        if row("after-build")["artifacts"] != row("build")["artifacts"]:
            findings.append(package + " check modified build")
    if row("cold")["exit"] == 0:
        ops.extend(["edit", "invalid", "revert"])
        if row("revert")["artifacts"] != row("build")["artifacts"]:
            findings.append(package + " changed artifacts after revert")
        if not re.search(r"error\[syntax\.", diagnostics(matrix, package + "-invalid")):
            findings.append(package + " missing invalid diagnostic")
    if package == "control":
        ops.append("cold-repeat")
        if row("cold-repeat")["artifacts"] != row("cold")["artifacts"]:
            findings.append(package + " unstable independent dependency build")
    if "outputs" in row("build") and not row("build")["exit"]:
        outputs = row("build")["outputs"]
        assert outputs
        for op in ops:
            if op not in ("cold", "warm", "cold-repeat"):
                assert row(op)["outputs"] == outputs, (package, op)
    if "outputs" in row("cold"):
        assert not row("cold")["outputs"] and not row("warm")["outputs"]
    print(package, "reference", reference_row["exit"], "release",
          " ".join(f'{op}={row(op)["exit"]}/{row(op)["wall_ms"]}' for op in ops),
          "peak_RSS", max(row(op)["rss_bytes"] for op in ops))
    for op in ops:
        entry = row(op)
        if op == "invalid":
            if entry["exit"] != 65:
                findings.append(f'{package} invalid exit {entry["exit"]}')
        elif entry["exit"]:
            label = package + "-cold"
            parity = entry["exit"] == reference_row["exit"] and diagnostics(matrix, entry["name"]) == diagnostics(baseline, label)
            findings.append(f'{entry["name"]} exit {entry["exit"]} matches reference cold diagnostic={parity}')
artifacts = samples["ecom-cold"]["artifacts"]
assert len(artifacts) == 3
for label in ("ecom-warm", "control-cold", "control-warm", "control-cold-repeat"):
    if samples[label]["artifacts"] != artifacts:
        findings.append("independent Ecom dependency mismatch " + label)
for path, digest in artifacts.items():
    name = path.split("/")[1]
    if "outputs" in samples[name + "-build"]:
        print(name, digest, "standalone identical", digest in samples[name + "-build"]["outputs"].values())
print("exit counts", dict(Counter(r["exit"] for r in samples.values())))
print("findings", len(findings))
for finding in findings:
    print(finding)
