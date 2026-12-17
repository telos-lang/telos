"""Compare generated Java source with a member-wise inferred Python surface.

Both run on the unchanged original and on a temporary fourth-arm extension.
The generated Java source is retained as evidence. Python diagnostics are
exploratory, but every unexpected error outside the probe is fatal.
"""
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


def extension_module():
    spec = importlib.util.spec_from_file_location("extension", ROOT / "experiments/extension/extend.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main() -> None:
    extension = extension_module()
    evidence = HERE / "evidence"
    evidence.mkdir(exist_ok=True)
    log = evidence / "verification.log"
    log.write_text("")
    outcomes = {}
    with tempfile.TemporaryDirectory(prefix="aegis-surface-") as temp:
        tmp = Path(temp)
        frozen = tmp / "snapshot"
        frozen.mkdir()
        fingerprints = {
            language: extension.snapshot(ROOT / language / "aegis", frozen / language)
            for language in ("java", "python")
        }
        for arm_count in (3, 4):
            stage = tmp / str(arm_count)
            stage.mkdir()
            java = stage / "java"
            python = stage / "python"
            for language, target in (("java", java), ("python", python)):
                shutil.copytree(frozen / language, target)
                if arm_count == 4:
                    for path in (target / "src").rglob("*.java" if language == "java" else "*.py"):
                        editor = extension.edit_java if language == "java" else extension.edit_python
                        path.write_text(editor(path.name, path.read_text()))

            java_home = os.environ.get("JAVA_HOME")
            javac = str(Path(java_home) / "bin/javac") if java_home else "javac"
            jvm = str(Path(java_home) / "bin/java") if java_home else "java"
            classes = java / "classes"
            sources = sorted(str(path) for path in (java / "src").rglob("*.java"))
            extension.run([javac, "--release", "17", "-Xlint:all", "-Werror", "-d", str(classes),
                           *sources, str(HERE / "GenerateSurface.java")], java, log)
            output = evidence / f"java-{arm_count}"
            output.mkdir(exist_ok=True)
            extension.run([jvm, "-cp", str(classes), "aegis.experiment.GenerateSurface", str(output)], java, log)
            witnesses = [str(HERE / "GeneratedWitness.java")]
            if arm_count == 4:
                witnesses.append(str(HERE / "GeneratedVectorWitness.java"))
            extension.run([javac, "--release", "17", "-Xlint:all", "-Werror", "-cp", str(classes),
                           "-d", str(classes), *sorted(str(path) for path in output.glob("*.java")), *witnesses], java, log)
            extension.run([jvm, "-cp", str(classes), "aegis.experiment.GeneratedWitness"], java, log)
            if arm_count == 4:
                extension.run([jvm, "-cp", str(classes), "aegis.experiment.GeneratedVectorWitness"], java, log)

            negative = subprocess.run(
                [javac, "--release", "17", "-XDrawDiagnostics", "-cp", str(classes),
                 "-d", str(classes), str(HERE / "GeneratedNegative.java")],
                cwd=java, capture_output=True, text=True,
            )
            if negative.returncode != 1 or "compiler.err.prob.found.req" not in negative.stderr:
                raise RuntimeError((negative.returncode, negative.stdout, negative.stderr))
            with log.open("a") as file:
                file.write(f"EXPECTED REJECT generated {arm_count}:\n{negative.stderr}")


            probe = python / "typing_tests/positive/inferred_surface.py"
            code = (HERE / "inferred_surface.py").read_text()
            if arm_count == 4:
                code = code.replace("    ModuleArtifact, ModuleJob,", "    ModuleArtifact, ModuleJob, VectorKernelArtifact, VectorKernelJob,")
                code = code.replace("    assert_type(surface.build(job=job", "    assert_type(surface.build(VectorKernelJob(\"v\"), Backend.LOCAL), Pair[VectorKernelArtifact])\n    assert_type(surface.build(job=job")
                code = code.replace('    assert a.calls == b.calls == 4', '''    v = surface.build(VectorKernelJob("v"), Backend.REMOTE)
    assert v == Pair(VectorKernelArtifact("A", "REMOTE:v"), VectorKernelArtifact("B", "REMOTE:v"))
    assert a.calls == b.calls == 5''')
            probe.write_text(code)
            env = {**os.environ, "PYTHONPATH": str(python / "src"), "MYPYPATH": str(python / "src")}
            extension.run([sys.executable, str(probe)], python, log, env)

            for checker in ("mypy", "pyright"):
                args = [sys.executable, "-m", checker]
                if checker == "pyright":
                    args += ["--pythonpath", sys.executable, "--outputjson"]
                args.append(str(probe.relative_to(python)))
                result = subprocess.run(args, cwd=python, env=env, capture_output=True, text=True)
                if result.returncode not in (0, 1):
                    raise RuntimeError((args, result.stdout, result.stderr))
                if checker == "pyright":
                    errors = [d for d in json.loads(result.stdout)["generalDiagnostics"] if d["severity"] == "error"]
                    if any(Path(d["file"]).name != probe.name or d.get("rule") in ("reportMissingImports", "reportUndefinedVariable") for d in errors):
                        raise RuntimeError(errors)
                    count = len(errors)
                else:
                    errors = [line for line in result.stdout.splitlines() if ": error:" in line]
                    if any(probe.name not in line or "[import" in line or "[name-defined]" in line for line in errors):
                        raise RuntimeError(errors)
                    count = len(errors)
                if bool(count) != bool(result.returncode):
                    raise RuntimeError((args, result.stdout, result.stderr))
                outcomes[f"{arm_count}/{checker}"] = {"exit": result.returncode, "errors": count}
                with log.open("a") as file:
                    file.write(f"PROBE {arm_count} {checker}: exit={result.returncode}\n{result.stdout}{result.stderr}\n")
                print(f"PROBE {arm_count} {checker}: {count} errors", flush=True)
    (evidence / "inputs.json").write_text(json.dumps(fingerprints, indent=2) + "\n")
    (evidence / "results.json").write_text(json.dumps(outcomes, indent=2) + "\n")


if __name__ == "__main__":
    main()
