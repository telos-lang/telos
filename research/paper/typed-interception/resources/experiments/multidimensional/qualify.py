"""Qualify the multidimensional scheduling experiment against frozen baselines."""

from __future__ import annotations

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
    results = {}
    with tempfile.TemporaryDirectory(prefix="aegis-diamond-") as temp:
        tmp = Path(temp)
        java, python = tmp / "java", tmp / "python"
        inputs = {
            language: util.snapshot(ROOT / language / "aegis", target)
            for language, target in (("java", java), ("python", python))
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
                str(HERE / "Scheduling.java"),
                str(HERE / "SchedulingWitness.java"),
            ],
            java,
            log,
        )
        util.run([jvm, "-cp", str(classes), "aegis.experiment.SchedulingWitness"], java, log)
        for filename, category in (
            ("AmbiguousOverload.java", "compiler.err.ref.ambiguous"),
            ("WrongMeet.java", "compiler.err.prob.found.req"),
            ("WrongArguments.java", "compiler.err.cant.apply.symbol"),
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
                    str(HERE / filename),
                ],
                cwd=java,
                text=True,
                capture_output=True,
                check=False,
            )
            if result.returncode != 1 or category not in result.stderr:
                raise RuntimeError((filename, result.returncode, result.stderr))
            with log.open("a") as stream:
                stream.write(f"EXPECTED REJECT javac: {filename}\n{result.stderr}")
            print(f"EXPECTED REJECT javac: {filename}", flush=True)
        results["java"] = {"runtime": "pass", "negative": 3}

        for name in ("scheduling_core.py", "scheduling_portable.py"):
            shutil.copy2(HERE / name, python / "src/aegis" / name)
        shutil.copy2(HERE / "test_portable.py", python / "tests/test_portable.py")
        env = {**os.environ, "PYTHONPATH": str(python / "src"), "MYPYPATH": str(python / "src")}

        # First certify the portable implementation with no exploratory source present.
        util.run([sys.executable, "-m", "pytest", "-q", "tests/test_portable.py"], python, log, env)
        util.run([sys.executable, "-m", "mypy"], python, log, env)
        util.run(
            [sys.executable, "-m", "pyright", "--pythonpath", sys.executable], python, log, env
        )

        shutil.copy2(HERE / "scheduling.py", python / "src/aegis/scheduling.py")
        shutil.copy2(HERE / "test_scheduling.py", python / "tests/test_scheduling.py")
        fixtures = ("wrong_meet.py", "wrong_arguments.py", "missing_meet.py", "mapped_diamond.py")
        for name in fixtures:
            destination = "negative" if name.startswith("wrong_") else "probes"
            shutil.copy2(HERE / name, python / "typing_tests" / destination / name)
        util.run(
            [
                sys.executable,
                "-m",
                "pytest",
                "-q",
                "tests/test_scheduling.py",
                "tests/test_portable.py",
            ],
            python,
            log,
            env,
        )
        results["python"] = {"runtime": "pass", "portable_typing": "pass", "probes": {}}

        # The full overloaded surface is an exploratory checker-specific gate.
        # Allow only its known overlap diagnostic, never an unrelated failure.
        full = subprocess.run(
            [sys.executable, "-m", "mypy"],
            cwd=python,
            env=env,
            text=True,
            capture_output=True,
            check=False,
        )
        errors = [line for line in full.stdout.splitlines() if ": error:" in line]
        if (
            full.returncode not in (0, 1)
            or bool(errors) != bool(full.returncode)
            or any(
                "src/aegis/scheduling.py:" not in line or "[overload-overlap]" not in line
                for line in errors
            )
        ):
            raise RuntimeError((full.returncode, full.stdout, full.stderr))
        with log.open("a") as stream:
            stream.write(
                f"PROBE mypy full diamond: exit={full.returncode}\n{full.stdout}{full.stderr}\n"
            )
        print(f"PROBE mypy full diamond: {len(errors)} errors", flush=True)
        results["python"]["full_diamond_mypy"] = {"exit": full.returncode, "errors": len(errors)}
        util.run(
            [sys.executable, "-m", "pyright", "--pythonpath", sys.executable], python, log, env
        )
        results["python"]["full_diamond_pyright"] = "pass"

        for name in fixtures:
            negative = name.startswith("wrong_")
            path = f"typing_tests/{'negative' if negative else 'probes'}/{name}"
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
                if result.returncode not in (0, 1):
                    raise RuntimeError((command, result.stdout, result.stderr))
                if checker == "pyright":
                    errors = [
                        d
                        for d in json.loads(result.stdout)["generalDiagnostics"]
                        if d["severity"] == "error"
                    ]
                    if any(
                        Path(d["file"]).name != name
                        or d.get("rule") in ("reportMissingImports", "reportUndefinedVariable")
                        for d in errors
                    ):
                        raise RuntimeError(errors)
                    categories = sorted({d.get("rule", "") for d in errors})
                else:
                    errors = [line for line in result.stdout.splitlines() if ": error:" in line]
                    if any(
                        (
                            name not in line
                            and not (
                                name == "mapped_diamond.py"
                                and "src/aegis/scheduling.py:" in line
                                and "[overload-overlap]" in line
                            )
                        )
                        or "[import" in line
                        or "[name-defined]" in line
                        for line in errors
                    ):
                        raise RuntimeError(errors)
                    categories = sorted({line.rsplit("[", 1)[-1].rstrip("]") for line in errors})
                if bool(errors) != bool(result.returncode):
                    raise RuntimeError((result.returncode, errors))
                if negative:
                    expected = (
                        {"arg-type", "return-value", "misc"}
                        if checker == "mypy"
                        else {"reportArgumentType", "reportReturnType", "reportCallIssue"}
                    )
                    if not errors or not set(categories) <= expected:
                        raise RuntimeError((name, checker, categories))
                label = "EXPECTED REJECT" if negative else "PROBE"
                with log.open("a") as stream:
                    stream.write(
                        f"{label} {checker} {name}: exit={result.returncode}\n"
                        f"{result.stdout}{result.stderr}\n"
                    )
                print(f"{label} {checker} {name}: {len(errors)} errors", flush=True)
                results["python"]["probes"][f"{checker}/{name}"] = {
                    "exit": result.returncode,
                    "errors": len(errors),
                    "categories": categories,
                }
    (evidence / "inputs.json").write_text(json.dumps(inputs, indent=2) + "\n")
    (evidence / "results.json").write_text(json.dumps(results, indent=2) + "\n")


if __name__ == "__main__":
    main()
