"""Measure just the two resident file comparisons on warmed package inputs."""
from pathlib import Path
import hashlib
import json
import statistics
import subprocess
import tempfile

here = Path(__file__).resolve().parent
module = Path("archon/src/build/retained.rs")
source = module.read_text()
assert hashlib.sha256(module.read_bytes()).hexdigest() in (here / "formatted.sha256").read_text()
inputs = json.loads((here / "trials/samples.json").read_text())["inputs"]
for path in ("artifacts/universe.telosc", "toolchain.toml"):
    assert hashlib.sha256(Path(path).read_bytes()).hexdigest() == inputs[path]
helper = source[source.index("fn same_file("):source.index("impl ResidentToolchain {")]
driver = """use std::{fs, io::{self, Read}, path::Path, time::Instant};
""" + helper + """
fn main() {
    let definition = Path::new("toolchain.toml");
    let universe = Path::new("artifacts/universe.telosc");
    let text = fs::read(definition).unwrap();
    let bytes = fs::read(universe).unwrap();
    for _ in 0..21 {
        let start = Instant::now();
        for _ in 0..2 {
            assert!(same_file(definition, &text).unwrap());
            assert!(same_file(universe, &bytes).unwrap());
        }
        println!("{}", start.elapsed().as_nanos());
    }
}
"""
with tempfile.TemporaryDirectory() as temp:
    path = Path(temp) / "read_floor.rs"
    path.write_text(driver)
    exe = path.with_suffix("")
    subprocess.run(["rustc", "--edition=2024", "-O", "-Cpanic=abort", str(path), "-o", str(exe)], check=True)
    ns = list(map(int, subprocess.check_output([exe], text=True).splitlines()))
    assert len(ns) == 21
    ms = [t / 1e6 for t in ns[1:]]
    print("bytes per pair", 2 * sum(Path(f).stat().st_size for f in ("toolchain.toml", "artifacts/universe.telosc")))
    print("elapsed ns including warmup", ns)
    print("excluding warmup, n=20 median/min/max ms", statistics.median(ms), min(ms), max(ms))
