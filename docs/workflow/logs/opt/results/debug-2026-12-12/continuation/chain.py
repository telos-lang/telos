"""Exercise full admission with a fixed source payload per dependency."""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

parser = argparse.ArgumentParser()
parser.add_argument("binary", type=Path)
parser.add_argument("out", type=Path)
parser.add_argument("depth", nargs="+", type=int)
args = parser.parse_args()
repo = Path.cwd()
binary, out = args.binary.resolve(), args.out.resolve()
out.mkdir(parents=True, exist_ok=False)
records = dict(binary=digest(binary), universe=digest(repo/"artifacts/universe.telosc"), runs=[])
for depth in args.depth:
    with tempfile.TemporaryDirectory(prefix="telos-opt-chain-") as tmp:
        root = Path(tmp)
        toolchain = root / "toolchain"
        (toolchain / "artifacts").mkdir(parents=True)
        for path in ("toolchain.toml", "artifacts/universe.telosc"):
            shutil.copy2(repo / path, toolchain / path)
        env = {k: v for k, v in os.environ.items() if not k.startswith(("TELOS_", "ARCHON_"))}
        env.update(TELOS_UNIVERSE_ARTIFACT=str(toolchain / "artifacts/universe.telosc"),
                   ARCHON_TOOLCHAIN=str(toolchain), TELOS_UNIVERSE_ARTIFACT_STRICT="1", RUST_MIN_STACK="33554432")
        previous = None
        for i in range(depth + 1):
            name = f"layer{i:02}"
            package = root / name
            (package / "src").mkdir(parents=True)
            manifest = package / "Archon.toml"
            config = f'[package]\nname = "{name}"\nnamespace = "{name}"\nversion = "0.1.0"\n[lib]\n'
            if previous:
                config += f'[dependencies]\n{previous} = {{ path = "../{previous}" }}\n'
            manifest.write_text(config)
            (package / "src/.telos").write_text("export value\nlet value = 1\n")
            previous = name
        for state in ("cold", "warm"):
            name = f"{depth}-{state}"
            report = root / (state + ".json")
            command = ["/usr/bin/time", "-l", str(binary), "--perf-report", str(report),
                       "--perf-level", "detailed", "--perf-run-id", name, "check",
                       "--manifest-path", str(manifest), "--toolchain", str(toolchain),
                       "--target-dir", str(root / "target"), "--offline", "--plain"]
            proc = subprocess.run(command, env=env, cwd=root, text=True, capture_output=True)
            (out/(name + ".txt")).write_text(proc.stdout + "\n" + proc.stderr)
            proc.check_returncode()
            spans = json.loads(report.read_text())["spans"]
            decode = [s["tags"] for s in spans if s["phase"] == "artifact.admission.decode"]
            counts = Counter(t.get("portable_decode", "unscoped") for t in decode)
            native = sum(s["phase"] == "artifact.admission.semantic_generation" for s in spans)
            files = sorted(root.glob("layer*/.telos/build/debug/*.telosc"))
            hashes = {p.name:digest(p) for p in files}
            sample = dict(name=name, depth=depth, state=state, decode=decode, counts=dict(counts), native=native,
                          artifact_sizes=[p.stat().st_size for p in files], artifacts=hashes,
                          rss=int(re.search(r"(\d+)\s+maximum resident set size", proc.stderr)[1]))
            print(name, dict(counts), native, sample["artifact_sizes"], sample["rss"], flush=True)
            if state == "warm":
                assert records["runs"][-1]["artifacts"] == hashes
            records["runs"].append(sample)
            (out/"samples.json").write_text(json.dumps(records, indent=2) + "\n")
            assert len(hashes) == depth and len(decode) == native
            if counts["miss"]:
                assert counts["miss"] == depth and counts["hit"] == native - depth
