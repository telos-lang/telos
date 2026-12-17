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
import shutil
import subprocess
import tempfile
from pathlib import Path

from extend_application import extend

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]

# Each tuple specifies phase and exact output obligation. Runtime failures
# must reach the requested phase and preserve the expected diagnostic.
MAIN_MARKERS = (
    "PASS T01 native build family",
    "PASS application explicit replication and correlated union",
    "PASS application nonidentity argument gateway",
    "PASS application typed retained operations",
    "PASS application failure boundaries",
    "PASS T06 T07 retained proceed and forwarding",
    "PASS T09 revocation placement",
    "PASS T04 native dispatch diamond",
    "PASS T10 native live reselection with replacement",
    "PASS T09 native quota and closed worker capability",
    "PASS application explicit publication and retained body replay",
    "PASS application erased argument and result controls",
)
APPLICATION_CASES = {
    "main": ("run", MAIN_MARKERS),
    "app-fourth": ("run", MAIN_MARKERS + ("PASS application fourth-arm extension",)),
    "app-wrong-lowering": ("negative", ("error[type.generic.inference_conflict]", "(ExpressionText) -> Expression", "(ExpressionText) -> Statement")),
    "app-wrong-result": ("negative", ("error[type.generic.inference_conflict]", "(Worker, Expression, String) -> ExpressionArtifact", "(Worker, Expression, String) -> StatementArtifact")),
    "app-wrong-replacement": ("negative", ("error[type.call.argument_mismatch]", "BuildArgs<Expression>", "BuildArgs<Statement>")),
    "app-wrong-forward": ("negative", ("error[type.call.argument_mismatch]", "required `Worker`", "proven `Int`")),
    "app-wrong-nested": ("negative", ("error[type.return.mismatch]", "Envelope<Pair<ExpressionArtifact>>", "Envelope<Pair<StatementArtifact>>")),
    "app-wrong-key": ("negative", ("error[type.call.argument_mismatch]", "Key<ExpressionArtifact>", "Key<StatementArtifact>")),
    "app-wrong-union": ("negative", ("error[type.return.mismatch]", "Pair<ExpressionArtifact> | Pair<StatementArtifact> | Pair<ModuleArtifact>")),
}
CASES = {
    **APPLICATION_CASES,
    "app-native": ("run", ("PASS T02 T03 native transforming replication", "PASS T08 native nested replication and enclosure")),
    "app-native-arguments": ("run", ("PASS T05 Aegis fixed native argument gateway",)),
    "app-fourth-native": ("run", ("PASS T12 native fourth-arm mapped surface",)),
    "direct": ("run", ("PASS T01 native build family",)),
    "continuation": ("run", ("PASS T06 T07 retained proceed and forwarding", "PASS T09 revocation placement")),
    "diamond": ("run", ("PASS T04 native dispatch diamond",)),
    "capability": ("run", ("PASS T09 closed capability",)),
    "live-reselection": ("run", ("PASS T10 live reselection with replacement",)),
    "missing-meet": ("negative", ("error[route.incoherent]", "declare an explicit arm for their meet")),
    "wrong-pair": ("negative", ("error[type.return.mismatch]", "Pair<ExpressionArtifact>")),
    "wrong-union": ("negative", ("error[type.return.mismatch]", "Pair<ExpressionArtifact> | Pair<StatementArtifact> | Pair<ModuleArtifact>")),
    "integrated-native": ("run", ("PASS T01 direct overloaded build", "PASS T03 typed replication and generic retrieval", "PASS T02 exact correlated result union")),
    "upstream-transform-control": ("run", ("PASS upstream selected-arm transform",)),
    "upstream-transform-wrong-result": ("runtime-negative", ("value does not satisfy the selected interception contract",)),
    "fourth-arm": ("run", ("PASS T12 direct fourth arm", "PASS T12 mapped fourth arm", "PASS T03 typed replication and generic retrieval", "PASS T02 exact correlated result union")),
    "nested-interception": ("run", ("PASS T08 nested ordinary interception",)),
    "nested-transforming": ("run", ("PASS T08 nested transforming interception",)),
    "transform-structural": ("check-blocker", ("error[type.annotation.unsupported]", "duplicate protocol member selector")),
    "diamond-structural": ("check-blocker", ("error[route.non-monotone-result]",)),
    "nonidentity-map": ("run", ("PASS fixed nominal argument mapping",)),
    "nonidentity-unsupported-generic": ("negative", ("Proxy.transforming currently requires an identity argument map",)),
    "nonidentity-fixed": ("run", ("PASS T05 fixed native argument mapping and checked lowering",)),
    "nonidentity-nested": ("run", ("PASS T05 T08 nested fixed argument and result mapping",)),
    "generic-lowering-contract": ("run", ("PASS generic LowerArguments conformance and fixed product",)),
    "native-typed-lowering": ("run", ("PASS T05 generic native typed lowering",)),
    "native-lowering-overloads": ("run", ("PASS typed lowering heterogeneous fixed selectors",)),
    "native-lowering-gc": ("run", ("PASS typed lowering partial result survives forced GC",)),
    "native-lowering-nested": ("run", ("PASS nested typed argument lowering",)),
    "native-lowering-wrong-mapper": ("negative", ("error[type.generic.constraint_unsatisfied]", "LowerArguments")),
    "native-lowering-nominal": ("run", ("PASS typed lowering nominal fixed overloads",)),
    "app-typed-inputs": ("run", ("PASS Aegis typed deferred source inputs",)),
}


def digest(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--characterize", action="store_true")
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument("--case", choices=tuple(CASES), action="append")
    selection.add_argument("--application", action="store_true",
                           help="qualify the working modular application and its negative controls")
    parser.add_argument("--compiler", type=Path, default=ROOT / "target/debug/telos")
    parser.add_argument("--universe", type=Path, default=ROOT / "artifacts/universe.telosc")
    parser.add_argument("--evidence-dir", type=Path, default=HERE / "evidence",
                        help="write this run's evidence separately from earlier qualification")
    options = parser.parse_args()
    compiler, universe = options.compiler.resolve(), options.universe.resolve()
    evidence = options.evidence_dir.resolve()
    evidence.mkdir(parents=True, exist_ok=True)
    sources = {
        name: HERE / ("src/main.telos" if name == "main" else f"fixtures/{name}.telos")
        for name in (options.case or (APPLICATION_CASES if options.application else CASES))
    }
    fingerprints = {
        "compiler": digest(compiler), "universe": digest(universe),
        "git_head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "source": {name: digest(path) for name, path in sources.items()},
        "harness": digest(Path(__file__)),
        "extension": digest(HERE / "extend_application.py"),
        "application": {str(path.relative_to(HERE / "src")): digest(path)
                        for path in sorted((HERE / "src").rglob("*"))
                        if path.is_file() and (path.suffix == ".telos" or path.name == ".telos")},
    }
    results = {}
    with tempfile.TemporaryDirectory(prefix="aegis-native-") as directory:
        temp = Path(directory)
        # Freeze the entire modular source tree once. Independent legacy
        # fixtures remain single-module packages with their original identity.
        frozen = temp / "application"
        frozen.mkdir()
        for relative, expected in fingerprints["application"].items():
            source = HERE / "src" / relative
            target = frozen / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(source.read_bytes())
            if digest(target) != expected:
                raise RuntimeError(f"application changed while snapshotting: {relative}")

        for name, source in sources.items():
            package = temp / name / "src"
            package.parent.mkdir(parents=True)
            if name == "main" or name.startswith("app-"):
                shutil.copytree(frozen, package)
                if name in {"app-fourth", "app-fourth-native"}:
                    patch, changes = extend(package)
                    if name == "app-fourth":
                        (evidence / "application-fourth-arm.patch").write_text(patch)
                        (evidence / "application-fourth-arm-changes.json").write_text(
                            json.dumps(changes, indent=2) + "\n")
            else:
                package.mkdir()
                (package / ".telos").write_text("expose .main\n")
            (package / "main.telos").write_bytes(source.read_bytes())
            if digest(package / "main.telos") != fingerprints["source"][name]:
                raise RuntimeError(f"source changed while snapshotting: {name}")
            fingerprints.setdefault("tested_packages", {})[name] = {
                str(path.relative_to(package)): digest(path)
                for path in sorted(package.rglob("*")) if path.is_file()
            }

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
                           and code == (5 if mode in {"runtime-blocker", "runtime-negative"} else 0)
                           and all(marker in text for marker in markers))
            state = ("blocked" if mode.endswith("blocker") else
                     "expected-rejection" if mode in {"negative", "runtime-negative"} else "pass") if matched else "unexpected"
            results[name] = {"status": state, "phases": phases, "markers": list(markers)}
            (evidence / f"qualified-{name}.log").write_text("".join(log))
            print(f"{name}: {state} ({phases[-1]['phase']}, exit={code})", flush=True)

    if fingerprints["compiler"] != digest(compiler) or fingerprints["universe"] != digest(universe):
        raise RuntimeError("toolchain inputs changed during the run; evidence is not a stable qualification")
    if any(digest(path) != fingerprints["source"][name] for name, path in sources.items()):
        raise RuntimeError("source inputs changed during the run")
    if any(digest(HERE / "src" / path) != expected
           for path, expected in fingerprints["application"].items()):
        raise RuntimeError("application modules changed during the run")
    if fingerprints["extension"] != digest(HERE / "extend_application.py"):
        raise RuntimeError("extension script changed during the run")
    if fingerprints["harness"] != digest(Path(__file__)):
        raise RuntimeError("harness changed during the run")
    suffix = "-application" if options.application else "-subset" if options.case else ""
    (evidence / f"inputs{suffix}.json").write_text(json.dumps(fingerprints, indent=2) + "\n")
    (evidence / f"results{suffix}.json").write_text(json.dumps(results, indent=2) + "\n")
    if not options.case and not options.application:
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
