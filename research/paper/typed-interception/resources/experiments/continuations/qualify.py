"""Qualify continuation experiments with fingerprinted dependency snapshots."""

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

    # Freeze the previous experiment modules as well as this experiment's sources.
    dependencies = {
        "arguments": ("ArgumentMapping.java", "test_arguments.py", "argument_mapping.py"),
        "multidimensional": (
            "Scheduling.java",
            "scheduling_core.py",
            "scheduling_portable.py",
            "test_portable.py",
        ),
        "continuations": tuple(
            p.name for p in sorted(HERE.iterdir()) if p.suffix in {".java", ".py"}
        ),
        "extension": ("extend.py",),
    }
    with tempfile.TemporaryDirectory(prefix="aegis-continuations-") as temp:
        tmp = Path(temp)
        java, python = tmp / "java", tmp / "python"
        inputs = {
            language: util.snapshot(ROOT / language / "aegis", target)
            for language, target in (("java", java), ("python", python))
        }
        frozen = tmp / "experiments"
        fingerprints = {}
        for directory, filenames in dependencies.items():
            dest = frozen / directory
            dest.mkdir(parents=True)
            for name in filenames:
                source = HERE.parent / directory / name
                data = source.read_bytes()
                (dest / name).write_bytes(data)
                fingerprints[f"{directory}/{name}"] = hashlib.sha256(data).hexdigest()
        for relative, digest in fingerprints.items():
            if hashlib.sha256((HERE.parent / relative).read_bytes()).hexdigest() != digest:
                raise RuntimeError(f"experimental dependency changed during snapshot: {relative}")
        inputs["experiments"] = fingerprints
        fixture = frozen / "continuations"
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
                str(frozen / "arguments/ArgumentMapping.java"),
                str(frozen / "multidimensional/Scheduling.java"),
                str(fixture / "Continuations.java"),
                str(fixture / "ContinuationWitness.java"),
            ],
            java,
            log,
        )
        util.run([jvm, "-cp", str(classes), "aegis.Main"], java, log)
        util.run([jvm, "-cp", str(classes), "aegis.experiment.ContinuationWitness"], java, log)
        results["java"]["runtime"] = "pass"
        for name in (
            "WrongReplacement.java",
            "WrongForward.java",
            "WrongNested.java",
            "WrongKey.java",
        ):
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
                    str(fixture / name),
                ],
                cwd=java,
                text=True,
                capture_output=True,
                check=False,
            )
            if (
                result.returncode != 1
                or not any(
                    code in result.stderr
                    for code in ("compiler.err.prob.found.req", "compiler.err.cant.apply.symbol")
                )
                or name not in result.stderr
            ):
                raise RuntimeError((name, result.returncode, result.stderr))
            with log.open("a") as stream:
                stream.write(f"EXPECTED REJECT javac: {name}\n{result.stderr}")
            print(f"EXPECTED REJECT javac: {name}", flush=True)
            results["java"][name] = "rejected"

        for directory, names in (
            ("arguments", ("argument_mapping.py", "test_arguments.py")),
            (
                "multidimensional",
                ("scheduling_core.py", "scheduling_portable.py", "test_portable.py"),
            ),
            ("continuations", ("continuations.py", "test_continuations.py")),
        ):
            for name in names:
                target = python / ("tests" if name.startswith("test_") else "src/aegis") / name
                shutil.copy2(frozen / directory / name, target)
        env = {**os.environ, "PYTHONPATH": str(python / "src"), "MYPYPATH": str(python / "src")}
        util.run([sys.executable, "-m", "pytest", "-q"], python, log, env)
        util.run([sys.executable, "-m", "mypy"], python, log, env)
        util.run(
            [sys.executable, "-m", "pyright", "--pythonpath", sys.executable], python, log, env
        )
        results["python"]["runtime_and_strict_typing"] = "pass"

        for name in ("wrong_replacement.py", "wrong_forward.py", "wrong_nested.py", "wrong_key.py"):
            destination = python / "typing_tests/negative" / name
            shutil.copy2(fixture / name, destination)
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
                    categories = sorted({d.get("rule", "") for d in errors})
                    valid = all(
                        Path(d["file"]).name == name
                        and d.get("rule")
                        in {"reportArgumentType", "reportReturnType", "reportCallIssue"}
                        for d in errors
                    )
                else:
                    errors = [line for line in result.stdout.splitlines() if ": error:" in line]
                    categories = sorted({line.rsplit("[", 1)[-1].rstrip("]") for line in errors})
                    valid = all(
                        path in line
                        and any(
                            f"[{code}]" in line for code in ("arg-type", "return-value", "misc")
                        )
                        for line in errors
                    )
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
