"""Compare numeric opcode IDs and locate writers of the 80 previously reviewed fields."""
from pathlib import Path
import csv
import hashlib
import os
import re
import subprocess

out = Path(__file__).resolve().parent
src = Path("telos-core/src")
bc = (src / "bytecode.rs").read_text()
arms = re.findall(r"^\s+Bytecode::(\w+).*? => (\d+),$", bc.split("opcode_indices! {")[1].split("\n}")[0], re.M)
indices = {int(index): name for name, index in arms}
assert len(arms) == len(indices) == len(set(indices.values())) == 185
assert sorted(indices) == list(range(len(indices)))
assert "names[$index] = stringify!($name)" in bc
if "BEFORE" in os.environ:
    old = (Path(os.environ["BEFORE"]) / src / "bytecode.rs").read_text()
    old_arms = re.findall(r"^\s+Bytecode::(\w+).*? => (\d+),$", old.split("pub fn index(&self)")[1], re.M)
    before = {int(index): name for name, index in old_arms}
    names = re.findall(r'"(\w+)"', old.split("BYTECODE_NAMES:")[1].split("];")[0])
    assert len(old_arms) == len(names) == 185 and before == indices
    with (out / "labels.csv").open("w") as f:
        rows = csv.writer(f, lineterminator="\n")
        rows.writerow(("index", "before_label", "after_label", "before_and_after_variant"))
        for i in range(len(names)):
            rows.writerow((i, names[i], indices[i], before[i]))
    print(len(names), "unchanged numeric IDs,", sum(indices[i] != x for i, x in enumerate(names)), "corrected labels")
else:
    for row in csv.DictReader((out / "labels.csv").open()):
        assert indices[int(row["index"])] == row["after_label"] == row["before_and_after_variant"]

rows = list(csv.DictReader((out.parent / "evidence/counter-audit.csv").open()))
assert len(rows) == 80
files = list((src / "vm").rglob("*.rs")) + [src / "heap/mod.rs", src / "primitive/fiber.rs"]
lines = [(p.relative_to(src), i, line) for p in sorted(files)
         for i, line in enumerate(p.read_text().splitlines(), start=1)]
with (out / "writers.csv").open("w") as f:
    writer = csv.writer(f, lineterminator="\n")
    writer.writerow(("field", "had_writer", "was_printed", "writer_candidates"))
    for row in rows:
        label = row["counter"]
        group, field = label.split(".")
        pat = re.compile(rf"vm_counter!\(\w+, {re.escape(label)}[,)]|\.{field}(?:\s*(?:\+=|=(?!=))|\.(?:entry|update)\()")
        hits = [f"{p}:{i}" for p, i, line in lines if pat.search(line) and "assert" not in line]
        writer.writerow((label, row["candidate_writer_sites_relative_to_telos_core_src"] != "none found", row["in_dump_summary"], " ".join(hits)))
        if not hits:
            print("inspect", label)
print("Reviewed", len(rows), "fields")

paths = subprocess.check_output(["git", "ls-files", "-co", "--exclude-standard", "-z", "--",
                                 "*.rs", "**/Cargo.toml", "Cargo.toml", "Cargo.lock", ".cargo/config.toml",
                                 "rust-toolchain.toml", "toolchain.toml", "artifacts/universe.telosc",
                                 "packages/universe/src", "examples/ecom/src", "benchmarks/vm/rif-layout-control/src",
                                 "packages/measure/src", "packages/hypothesis/src"]).decode().split("\0")
entries = []
for name in sorted(set(paths) - {""}):
    path = Path(name)
    if path.is_file():
        entries.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {name}\n")
fingerprint = hashlib.sha256("".join(entries).encode()).hexdigest()
print("Source inventory", len(entries), fingerprint)
if "BEFORE" in os.environ:
    with (out / "edits.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(("path", "starting_sha256", "current_sha256"))
        root = Path(os.environ["BEFORE"])
        for file in sorted(root.rglob("*")):
            if file.is_file():
                rel = file.relative_to(root)
                if file.read_bytes() != rel.read_bytes():
                    writer.writerow([rel, hashlib.sha256(file.read_bytes()).hexdigest(), hashlib.sha256(rel.read_bytes()).hexdigest()])
