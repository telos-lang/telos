"""Freeze guest inputs outside the checkout. Run once before Archon resolves locks."""
from hashlib import sha256
import csv
import os
from pathlib import Path
from shutil import copy2, copytree

out = Path(__file__).resolve().parent
scratch = Path(os.environ["CARGO_TARGET_DIR"]).resolve().parent
root = scratch / "guests"
root.mkdir()
for rel in ("packages/hypothesis", "packages/measure", "examples/ecom", "benchmarks/vm/rif-layout-control"):
    src = Path(rel)
    dst = root / rel
    copytree(src / "src", dst / "src")
    for name in ("Archon.toml", "Archon.lock"):
        if (src / name).is_file():
            copy2(src / name, dst / name)
for rel in ("toolchain.toml", "artifacts/universe.telosc"):
    (root / rel).parent.mkdir(exist_ok=True)
    copy2(rel, root / rel)
with (out / "guest-inputs.csv").open("w") as f:
    rows = csv.writer(f, lineterminator="\n")
    rows.writerow(("path", "sha256"))
    for path in sorted(p for p in root.rglob("*") if p.is_file()):
        assert path.read_bytes() == path.relative_to(root).read_bytes()
        rows.writerow((path.relative_to(root), sha256(path.read_bytes()).hexdigest()))

# Separate, checked copies. Never change timed registrations or the source checkout.
oracle = root / "examples/parity"
copytree(root / "examples/ecom", oracle)
stress = oracle / "src/stress.telos"
s = stress.read_text()
for n in (10000, 100000):
    assert s.count(f"let _ = priceBatch({n})") == 1
    s = s.replace(f"let _ = priceBatch({n})", f"expectEqual(priceBatch({n}).minorUnits, {9405 * (n // 10)})")
quotients = (divmod(i * 7, 40) for i in range(10000))
total = sum(q + int(r > 20 or (r == 20 and q % 2)) for q, r in quotients)
assert total == 8749125
assert s.rstrip().endswith("i = i + 1\n  }\n}")
stress.write_text(s.rstrip()[:-1] + f"""  expectEqual(total, {total})
  expectEqual(rate.apply(-20, rounding: Rounding::HalfEven), -4)
  expectEqual(rate.apply(-60, rounding: Rounding::HalfEven), -10)
}}
""")
(out / "parity.telos").write_bytes(stress.read_bytes())
