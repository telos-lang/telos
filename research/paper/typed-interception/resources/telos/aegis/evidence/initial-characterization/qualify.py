"""Characterize the native Aegis application using the existing debug toolchain.

No Cargo build, compiler edits, or Universe rebuild are performed. The default
mode fails if any known native blocker remains. --characterize accepts only
the exact recorded blocker diagnostics, not arbitrary failures.
"""

import argparse
import difflib
import hashlib
import json
import os
import shlex
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]

# Each tuple specifies phase and exact output obligation. Runtime failures
# must reach the requested phase and preserve the expected diagnostic.
REFINEMENT = "selected exposed arm does not refine its exposed route result"
CASES = {
    "main": ("run", ("PASS T01 native build family", "PASS T06 T07 retained proceed and forwarding", "PASS T09 revocation placement")),
    "direct": ("run", ("PASS T01 native build family",)),
    "continuation": ("run", ("PASS T06 T07 retained proceed and forwarding", "PASS T09 revocation placement")),
    "diamond": ("run", ("PASS T04 native dispatch diamond",)),
    "capability": ("run", ("PASS T09 closed capability",)),
    "live-reselection": ("run", ("PASS T10 live reselection with replacement",)),
    "missing-meet": ("negative", ("error[route.incoherent]", "declare an explicit arm for their meet")),
    "wrong-pair": ("negative", ("error[type.return.mismatch]", "Pair<ExpressionArtifact>")),
    "wrong-union": ("negative", ("error[type.return.mismatch]", "Pair<ExpressionArtifact> | Pair<StatementArtifact> | Pair<ModuleArtifact>")),
    "integrated-native": ("runtime-blocker", ("PASS T01 direct overloaded build", "TRACE CREATE proxy", REFINEMENT)),
    "upstream-transform-control": ("runtime-blocker", (REFINEMENT,)),
    "fourth-arm": ("runtime-blocker", ("PASS T12 direct fourth arm", REFINEMENT)),
    "nested-interception": ("runtime-blocker", ("argument contract requires semantic callable metadata", "kind=ProxyStub")),
    "transform-structural": ("check-blocker", ("error[type.annotation.unsupported]", "duplicate protocol member selector")),
    "diamond-structural": ("check-blocker", ("error[route.non-monotone-result]",)),
    "nonidentity-map": ("check-blocker", ("Proxy.transforming currently requires an identity argument map",)),
}


def digest(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--characterize", action="store_true")
    parser.add_argument("--case", choices=tuple(CASES), action="append")
    parser.add_argument("--compiler", type=Path, default=ROOT / "target/debug/telos")
    parser.add_argument("--universe", type=Path, default=ROOT / "artifacts/universe.telosc")
    options = parser.parse_args()
    compiler, universe = options.compiler.resolve(), options.universe.resolve()
    evidence = HERE / "evidence"
    evidence.mkdir(exist_ok=True)
    sources = {
        name: HERE / ("src/main.telos" if name == "main" else f"fixtures/{name}.telos")
        for name in (options.case or CASES)
    }
    fingerprints = {
        "compiler": digest(compiler), "universe": digest(universe),
        "git_head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "source": {name: digest(path) for name, path in sources.items()},
        "harness": digest(Path(__file__)),
    }
    results = {}
    with tempfile.TemporaryDirectory(prefix="aegis-native-") as directory:
        temp = Path(directory)
        # Freeze source bytes before compiling; do not use live source during execution.
        for name, source in sources.items():
            package = temp / name / "src"
            package.mkdir(parents=True)
            (package / ".telos").write_text("expose .main\n")
            (package / "main.telos").write_bytes(source.read_bytes())
            if digest(package / "main.telos") != fingerprints["source"][name]:
                raise RuntimeError(f"source changed while snapshotting: {name}")

        for name in sources:
            mode, markers = CASES[name]
            package = temp / name / "src"
            output = package.parent / "aegis.telosc"
            common = ["--package-root", str(package), "--name", "aegis", "--version",
                      "0.1.0", "--entry", "main", "--universe", str(universe)]
            phases = []
            log = []

            def run(phase: str, args: list[str]) -> tuple[int, str]:
                command = [str(compiler), *args]
                proc = subprocess.run(command, cwd=ROOT, text=True,
                                      stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)
                phases.append({"phase": phase, "exit": proc.returncode})
                log.append(f"$ {shlex.join(command)}\n{proc.stdout}exit={proc.returncode}\n")
                return proc.returncode, proc.stdout

            code, text = run("check", ["check", *common])
            if mode in {"negative", "check-blocker"}:
                matched = code == 3 and all(marker in text for marker in markers)
            else:
                if code == 0:
                    code, text = run("compile", ["compile", *common, "--output", str(output),
                                                   "--state", str(package.parent / "state")])
                if code == 0:
                    code, text = run("run", ["run", "--universe", str(universe), str(output)])
                matched = (phases[-1]["phase"] == "run"
                           and code == (5 if mode == "runtime-blocker" else 0)
                           and all(marker in text for marker in markers))
            state = ("blocked" if mode.endswith("blocker") else
                     "expected-rejection" if mode == "negative" else "pass") if matched else "unexpected"
            results[name] = {"status": state, "phases": phases, "markers": list(markers)}
            (evidence / f"qualified-{name}.log").write_text("".join(log))
            print(f"{name}: {state} ({phases[-1]['phase']}, exit={code})", flush=True)

    if fingerprints["compiler"] != digest(compiler) or fingerprints["universe"] != digest(universe):
        raise RuntimeError("toolchain inputs changed during the run; evidence is not a stable qualification")
    if any(digest(path) != fingerprints["source"][name] for name, path in sources.items()):
        raise RuntimeError("source inputs changed during the run")
    if fingerprints["harness"] != digest(Path(__file__)):
        raise RuntimeError("harness changed during the run")
    suffix = "-subset" if options.case else ""
    (evidence / f"inputs{suffix}.json").write_text(json.dumps(fingerprints, indent=2) + "\n")
    (evidence / f"results{suffix}.json").write_text(json.dumps(results, indent=2) + "\n")
    if not options.case:
        baseline = (HERE / "fixtures/integrated-native.telos").read_text().split('let primary = Worker("A")')[0]
        extension = (HERE / "fixtures/fourth-arm.telos").read_text().split('let primary = Worker("A")')[0]
        patch = list(difflib.unified_diff(baseline.splitlines(True), extension.splitlines(True),
                                         "three-arm declarations", "four-arm declarations"))
        (evidence / "fourth-arm.patch").write_text("".join(patch))
        changes = {"added": sum(line.startswith("+") and not line.startswith("+++") for line in patch),
                   "removed": sum(line.startswith("-") and not line.startswith("---") for line in patch),
                   "scope": "declarations only; excludes test workload"}
        (evidence / "fourth-arm-changes.json").write_text(json.dumps(changes, indent=2) + "\n")
    unexpected = sum(item["status"] == "unexpected" for item in results.values())
    blocked = sum(item["status"] == "blocked" for item in results.values())
    print(f"Characterization: {len(results)} cases; {unexpected} unexpected; {blocked} blocked")
    return int(bool(unexpected or (blocked and not options.characterize)))


if __name__ == "__main__":
    raise SystemExit(main())
