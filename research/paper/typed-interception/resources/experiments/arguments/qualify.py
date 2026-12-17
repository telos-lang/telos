"""Qualify argument transformation against temporary, fingerprinted Aegis snapshots."""

from __future__ import annotations

import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def shared():
    spec = importlib.util.spec_from_file_location("extension", HERE.parent / "extension/extend.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main() -> None:
    util = shared()
    evidence = HERE / "evidence"
    evidence.mkdir(exist_ok=True)
    log = evidence / "verification.log"
    log.write_text("")
    results = {"java": {}, "python": {}}
    with tempfile.TemporaryDirectory(prefix="aegis-arguments-") as temp:
        tmp = Path(temp)
        java, python = tmp / "java", tmp / "python"
        inputs = {
            language: util.snapshot(ROOT / language / "aegis", target)
            for language, target in (("java", java), ("python", python))
        }
        inputs["experiment"] = {
            path.name: hashlib.sha256(path.read_bytes()).hexdigest()
            for path in sorted(HERE.iterdir())
            if path.suffix in {".java", ".py"}
        }
        java_home = os.environ.get("JAVA_HOME")
        javac = str(Path(java_home) / "bin/javac") if java_home else "javac"
        jvm = str(Path(java_home) / "bin/java") if java_home else "java"
        classes = java / "classes"
        sources = sorted(str(path) for path in (java / "src").rglob("*.java"))
        util.run(
            [
                javac,
                "--release",
                "17",
                "-Xlint:all",
                "-Werror",
                "-d",
                str(classes),
                *sources,
                str(HERE / "ArgumentMapping.java"),
                str(HERE / "ArgumentWitness.java"),
            ],
            java,
            log,
        )
        util.run([jvm, "-cp", str(classes), "aegis.experiment.ArgumentWitness"], java, log)
        results["java"]["runtime"] = "pass"
        for name, expected in {
            "WrongLowering.java": ("compiler.err.prob.found.req",),
            "WrongResult.java": ("compiler.err.prob.found.req",),
            "CollapsedSurface.java": ("compiler.err.already.defined",),
        }.items():
            result = subprocess.run(
                [
                    javac,
                    "--release",
                    "17",
                    "-XDrawDiagnostics",
                    "-cp",
                    str(classes),
                    "-d",
                    str(classes),
                    str(HERE / name),
                ],
                cwd=java,
                text=True,
                capture_output=True,
                check=False,
            )
            if result.returncode != 1 or not any(code in result.stderr for code in expected):
                raise RuntimeError((name, result.returncode, result.stderr))
            with log.open("a") as stream:
                stream.write(f"EXPECTED REJECT javac: {name}\n{result.stderr}")
            print(f"EXPECTED REJECT javac: {name}", flush=True)
            results["java"][name] = "rejected"

        shutil.copy2(HERE / "argument_mapping.py", python / "src/aegis/argument_mapping.py")
        shutil.copy2(HERE / "test_arguments.py", python / "tests/test_arguments.py")
        env = {**os.environ, "PYTHONPATH": str(python / "src"), "MYPYPATH": str(python / "src")}
        util.run([sys.executable, "-m", "pytest", "-q"], python, log, env)
        util.run([sys.executable, "-m", "mypy"], python, log, env)
        util.run(
            [sys.executable, "-m", "pyright", "--pythonpath", sys.executable], python, log, env
        )
        results["python"]["runtime_and_strict_typing"] = "pass"

        fixtures = {
            "wrong_lowering.py": (
                {"arg-type", "return-value"},
                {"reportArgumentType", "reportReturnType"},
            ),
            "wrong_result.py": (
                {"arg-type", "return-value"},
                {"reportArgumentType", "reportReturnType"},
            ),
            "wrong_shape.py": ({"call-arg"}, {"reportCallIssue"}),
            "collapsed_surface.py": (
                {"overload-cannot-match", "overload-overlap"},
                {"reportOverlappingOverload"},
            ),
        }
        for name, (mypy_codes, pyright_codes) in fixtures.items():
            destination = python / "typing_tests/negative" / name
            shutil.copy2(HERE / name, destination)
            path = str(destination.relative_to(python))
            for checker in ("mypy", "pyright"):
                command = [sys.executable, "-m", checker]
                if checker == "pyright":
                    command += [
                        "--project",
                        "typing_tests/pyrightconfig.json",
                        "--pythonpath",
                        sys.executable,
                        "--outputjson",
                    ]
                result = subprocess.run(
                    [*command, path],
                    cwd=python,
                    env=env,
                    text=True,
                    capture_output=True,
                    check=False,
                )
                if checker == "pyright":
                    errors = [
                        d
                        for d in json.loads(result.stdout)["generalDiagnostics"]
                        if d["severity"] == "error"
                    ]
                    valid = all(
                        Path(d["file"]).name == name and d.get("rule") in pyright_codes
                        for d in errors
                    )
                    categories = sorted({d.get("rule", "") for d in errors})
                else:
                    errors = [line for line in result.stdout.splitlines() if ": error:" in line]
                    valid = all(
                        path in line and any(f"[{code}]" in line for code in mypy_codes)
                        for line in errors
                    )
                    categories = sorted({line.rsplit("[", 1)[-1].rstrip("]") for line in errors})
                if result.returncode != 1 or not errors or not valid:
                    raise RuntimeError(
                        (name, checker, result.returncode, result.stdout, result.stderr)
                    )
                with log.open("a") as stream:
                    stream.write(
                        f"EXPECTED REJECT {checker}: {name}\n{result.stdout}{result.stderr}\n"
                    )
                print(f"EXPECTED REJECT {checker}: {name} ({len(errors)} errors)", flush=True)
                results["python"][f"{checker}/{name}"] = {
                    "errors": len(errors),
                    "categories": categories,
                }
    (evidence / "inputs.json").write_text(json.dumps(inputs, indent=2) + "\n")
    (evidence / "results.json").write_text(json.dumps(results, indent=2) + "\n")


if __name__ == "__main__":
    main()
