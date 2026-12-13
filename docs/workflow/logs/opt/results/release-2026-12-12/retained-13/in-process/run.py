"""Exercise two independent sessions in reversed order on private source copies."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

repo = Path.cwd()
here = Path(__file__).resolve().parent
out = here / sys.argv[2]
out.mkdir(exist_ok=False)
binary = Path(sys.argv[1]).resolve()
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def inputs():
    files = [repo / x for x in ("toolchain.toml", "artifacts/universe.telosc", "archon/examples/retained_check.rs")]
    for name in ("examples/ecom", "packages/measure", "packages/testkit", "packages/hypothesis"):
        files.append(repo / name / "Archon.toml")
        files.extend(p for p in sorted((repo / name / "src").rglob("*")) if p.is_file())
    return {str(f.relative_to(repo)): digest(f) for f in files}

env = {k: v for k, v in os.environ.items() if not k.startswith(("TELOS_", "ARCHON_"))}
env.update(RUST_MIN_STACK="33554432", TELOS_UNIVERSE_ARTIFACT_STRICT="1")
matrix = json.loads((here.parent / "matrix/samples.json").read_text())
data = dict(binary=digest(binary), inputs=inputs(), runs=[], completed=False, rounds=4)
assert data["inputs"]["artifacts/universe.telosc"] == matrix["universe"]
assert data["inputs"]["toolchain.toml"] == matrix["definition"]
for package in ("ecom", "measure"):
    edit = matrix["edits"][package]
    path = edit["path"]
    assert data["inputs"][path] == edit["before"]
    before, after = (b"units.units <= 0", b"units.units < 1") if package == "ecom" else (b"if a < 0", b"if a <= 0")
    assert hashlib.sha256((repo / path).read_bytes().replace(before, after, 1)).hexdigest() == edit["after"]

def save():
    (out / "samples.json").write_text(json.dumps(data, indent=2) + "\n")

save()
for session, order in enumerate([["retained", "ordinary"], ["ordinary", "retained"]], 1):
    for package in ["ecom", "measure"]:
        for mode in order:
            label = f"{package}-{session}-{mode}"
            result = subprocess.run(["/usr/bin/time", "-l", binary, package, mode, str(data["rounds"])],
                                    env=env, capture_output=True, text=True)
            (out / (label + ".txt")).write_text(result.stdout + result.stderr)
            print(label, result.returncode, flush=True)
            result.check_returncode()
            rows = [line.split() for line in result.stdout.splitlines()]
            assert [r[0] for r in rows] == ["setup", "first"] + ["exact", "edit", "edited-exact", "revert"] * data["rounds"] + ["teardown"]
            rss = next(int(line.split()[0]) for line in result.stderr.splitlines() if "maximum resident set size" in line)
            data["runs"].append(dict(package=package, session=session, mode=mode, rss_bytes=rss,
                                     samples=[dict(step=r[0], ns=int(r[1]), disposition=r[2:] or None) for r in rows]))
            save()
            assert data["inputs"] == inputs() and data["binary"] == digest(binary)
data["completed"] = True
save()
