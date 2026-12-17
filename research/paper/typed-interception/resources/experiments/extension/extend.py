"""Reproducible fourth-arm maintenance experiment on temporary source copies.

Run from any directory with the qualified Python environment. The three-arm
projects are never edited. Exact anchors fail closed on baseline drift.
Counts are textual source changes, not a claim of minimal or universal effort.
"""
from __future__ import annotations

import difflib
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
IGNORED = shutil.ignore_patterns(".venv", ".git", ".idea", "target", "out", "__pycache__", ".*cache", "evidence")
JOB = "VectorKernelJob"
RESULT = "VectorKernelArtifact"


def manifest(root: Path) -> dict[str, str]:
    """Fingerprint all experimental inputs, excluding build outputs and evidence."""
    result = {}
    for directory, subdirs, files in os.walk(root):
        path = Path(directory)
        ignored = IGNORED(directory, subdirs + files)
        subdirs[:] = sorted(name for name in subdirs if name not in ignored)
        for name in sorted(files):
            if name not in ignored:
                file = path / name
                result[str(file.relative_to(root))] = hashlib.sha256(file.read_bytes()).hexdigest()
    return result


def snapshot(source: Path, target: Path) -> dict[str, str]:
    """Abort if a concurrent edit makes a copied source tree inconsistent."""
    before = manifest(source)
    shutil.copytree(source, target, ignore=IGNORED)
    if before != manifest(target) or before != manifest(source):
        raise RuntimeError(f"baseline changed while snapshotting {source}")
    return before


def replace(text: str, old: str, new: str, count: int = 1) -> str:
    actual = text.count(old)
    if actual != count:
        raise ValueError(f"anchor expected {count}, found {actual}: {old!r}")
    return text.replace(old, new)


def add_after(text: str, anchor: str, added: str) -> str:
    return replace(text, anchor, anchor + added)


def block(text: str, start: str) -> str:
    """Extract a Java declaration body at a unique anchor (fixture source only)."""
    if text.count(start) != 1:
        raise ValueError(f"nonunique Java anchor: {start}")
    i = text.index(start)
    opening = text.index("{", i)
    depth = 0
    for j in range(opening, len(text)):
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
            if depth == 0:
                return text[i:j + 1]
    raise ValueError(start)


def vector(text: str) -> str:
    return (text.replace("CompileModule", "CompileVectorKernel")
            .replace("ModuleArtifact", RESULT).replace("ModuleJob", JOB)
            .replace("module", "vector kernel").replace("Module compilation", "Vector kernel compilation")
            .replace("Module-specific", "Vector-kernel-specific"))


def java_copy_arm(text: str, anchor: str) -> str:
    part = block(text, anchor)
    return add_after(text, part, "\n\n" + vector(part))


def java_imports(text: str) -> str:
    return add_after(text, "import aegis.Domain.ModuleJob;\n",
                     f"import aegis.Domain.{RESULT};\nimport aegis.Domain.{JOB};\n")


def edit_java(name: str, text: str) -> str:
    if name == "Domain.java":
        text = replace(text, "permits Expression, Statement, ModuleJob {",
                       f"permits Expression, Statement, ModuleJob, {JOB} {{")
        text = replace(text, "permits ExpressionArtifact, StatementArtifact, ModuleArtifact {",
                       f"permits ExpressionArtifact, StatementArtifact, ModuleArtifact, {RESULT} {{")
        text = java_copy_arm(text, "    public record ModuleJob(")
        text = java_copy_arm(text, "    public record ModuleArtifact(")
        line = "        ModuleArtifact build(ModuleJob job, Backend backend);"
        text = add_after(text, line, "\n\n" + vector(line))
        text = java_copy_arm(text, "        @Override\n        public ModuleArtifact build(")
        original = block(text, "        if (job instanceof ModuleJob module)")
        return add_after(text, original, "\n        " + original.strip().replace("ModuleJob", JOB).replace("module", "vector"))
    if name == "ReplicatedService.java":
        text = java_imports(text)
        line = "    Pair<ModuleArtifact> build(ModuleJob job, Backend backend);"
        return add_after(text, line, "\n\n" + vector(line))
    if name == "Typed.java":
        text = java_imports(text)
        text = java_copy_arm(text, "        @Override\n        public Pair<ModuleArtifact> build(")
        text = java_copy_arm(text, "    public record CompileModule(")
        original = block(text, "        if (job instanceof ModuleJob module)")
        return add_after(text, original, "\n        " + original.strip().replace("ModuleJob", JOB).replace("CompileModule", "CompileVectorKernel").replace("module", "vector"))
    if name == "Capabilities.java":
        text = java_imports(text)
        for body in ("return target.build(job, backend);", "return checked(() -> target.build(job, backend));"):
            original = ("            @Override\n"
                        "            public ModuleArtifact build(ModuleJob job, Backend backend) {\n"
                        f"                {body}\n"
                        "            }")
            text = add_after(text, original, "\n\n" + vector(original))
        return text
    return text


def python_imports(text: str) -> str:
    return add_after(text, "    ModuleJob,\n", f"    {RESULT},\n    {JOB},\n")


def duplicate_python_overloads(text: str) -> str:
    pattern = r"(?m)^([ ]*@overload\n[ ]*def (?:build|replicated_build)\(\s*(?:self, )?job: ModuleJob,[\s\S]*?\) -> (?:Pair\[ModuleArtifact\]|ModuleArtifact): \.\.\.)"
    matches = list(re.finditer(pattern, text))
    if not matches:
        raise ValueError("module overload not found")
    for match in reversed(matches):
        original = match.group(1)
        text = text[:match.end()] + "\n" + vector(original) + text[match.end():]
    return text


def duplicate_case(text: str) -> str:
    match = re.search(r"(?m)^( +case ModuleJob\(\):\n(?: +return [^\n]+\n))", text)
    if not match:
        raise ValueError("module case not found")
    original = match.group()
    return add_after(text, original, vector(original))


def edit_python(name: str, text: str) -> str:
    if name == "domain.py":
        for cls, alias in (("ModuleJob", "type Job"), ("ModuleArtifact", "type Artifact")):
            match = re.search(rf"(?ms)^@final\n@dataclass\(frozen=True, slots=True\)\nclass {cls}:.*?(?=\n\n\n{alias})", text)
            if not match:
                raise ValueError(cls)
            original = match.group()
            text = add_after(text, original, "\n\n\n" + vector(original))
        text = replace(text, "type Job = Expression | Statement | ModuleJob",
                       f"type Job = Expression | Statement | ModuleJob | {JOB}")
        text = replace(text, "type Artifact = ExpressionArtifact | StatementArtifact | ModuleArtifact",
                       f"type Artifact = ExpressionArtifact | StatementArtifact | ModuleArtifact | {RESULT}")
        return replace(text, "| Pair[ModuleArtifact]\n", f"| Pair[ModuleArtifact] | Pair[{RESULT}]\n")
    if name in ("services.py", "capabilities.py", "decorator.py", "correlated.py"):
        text = python_imports(text)
        text = duplicate_python_overloads(text)
        if name != "capabilities.py":
            text = duplicate_case(text)
        if name == "correlated.py":
            text = add_after(text, "    CompileModule,\n", "    CompileVectorKernel,\n")
        return text
    if name == "operations.py":
        text = python_imports(text)
        match = re.search(r"(?ms)^@dataclass\(frozen=True, slots=True\)\nclass CompileModule:.*?(?=\n\n\n@dataclass)", text)
        if not match:
            raise ValueError("CompileModule")
        return add_after(text, match.group(), "\n\n\n" + vector(match.group()))
    if name == "dispatch.py":
        text = replace(text, "from aegis.domain import Artifact, Backend, Expression, Job, ModuleJob, Statement",
                       f"from aegis.domain import Artifact, Backend, Expression, Job, ModuleJob, Statement, {JOB}")
        original = "@dispatch.register\ndef _module(job: ModuleJob, service: BuildService, backend: Backend) -> Artifact:\n    return service.build(job, backend)"
        return add_after(text, original, "\n\n\n" + original.replace("_module", "_vector").replace("ModuleJob", JOB))
    if name == "validated.py":
        text = python_imports(text)
        text = add_after(text, "    ModuleJob: ModuleArtifact,\n", f"    {JOB}: {RESULT},\n")
        return replace(text, "(ExpressionArtifact, StatementArtifact, ModuleArtifact)",
                       f"(ExpressionArtifact, StatementArtifact, ModuleArtifact, {RESULT})")
    return text


def measure(before: str, after: str) -> dict[str, int]:
    edits = list(difflib.ndiff(before.splitlines(), after.splitlines()))
    return {"added": sum(line.startswith("+ ") for line in edits),
            "removed": sum(line.startswith("- ") for line in edits)}


def transform(directory: Path, language: str, evidence: Path) -> dict[str, dict[str, int]]:
    extension, editor = (".java", edit_java) if language == "java" else (".py", edit_python)
    result = {}
    patches = []
    for path in sorted((directory / "src").rglob("*" + extension)):
        before = path.read_text()
        after = editor(path.name, before)
        if before != after:
            rel = str(path.relative_to(directory))
            result[rel] = measure(before, after)
            patches.extend(difflib.unified_diff(before.splitlines(True), after.splitlines(True),
                                                "baseline/" + rel, "extended/" + rel))
            path.write_text(after)
    (evidence / f"{language}.patch").write_text("".join(patches))
    return result


def run(command: list[str], cwd: Path, log: Path, env: dict[str, str] | None = None) -> None:
    """Run one qualification command and preserve its exit status and output."""
    result = subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True)
    with log.open("a") as file:
        file.write(f"$ {' '.join(command)}\n{result.stdout}{result.stderr}exit={result.returncode}\n")
    print(f"{command[0]} {command[1:3]}: exit={result.returncode}", flush=True)
    if result.returncode:
        print(result.stdout, result.stderr, file=sys.stderr)
        raise RuntimeError(f"failed: {command}")


def main() -> None:
    evidence = HERE / "evidence"
    evidence.mkdir(exist_ok=True)
    log = evidence / "verification.log"
    log.write_text("")
    counts = {}
    fingerprints = {}
    with tempfile.TemporaryDirectory(prefix="aegis-extension-") as temp:
        tmp = Path(temp)
        for language in ("java", "python"):
            baseline = ROOT / language / "aegis"
            target = tmp / language
            fingerprints[language] = snapshot(baseline, target)
            counts[language] = transform(target, language, evidence)
            if language == "java":
                java_home = os.environ.get("JAVA_HOME")
                javac = str(Path(java_home) / "bin/javac") if java_home else "javac"
                java = str(Path(java_home) / "bin/java") if java_home else "java"
                sources = sorted(str(path) for path in (target / "src").rglob("*.java"))
                classes = target / "classes"
                witness = HERE / "VectorWitness.java"
                run([javac, "--release", "17", "-Xlint:all", "-Werror", "-d", str(classes),
                     *sources, str(witness)], target, log)
                run([java, "-cp", str(classes), "aegis.Main"], target, log)
                run([java, "-cp", str(classes), "aegis.VectorWitness"], target, log)
                run(["bash", "verify.sh"], target, log)
            else:
                witness = target / "tests/test_vector.py"
                shutil.copy2(HERE / "test_vector.py", witness)
                env = {**os.environ, "PYTHONPATH": str(target / "src"),
                       "MYPYPATH": str(target / "src")}
                run([sys.executable, "-m", "aegis"], target, log, env)
                run([sys.executable, "-m", "pytest", "-q"], target, log, env)
                run([sys.executable, "-m", "mypy"], target, log, env)
                run([sys.executable, "-m", "pyright", "--pythonpath", sys.executable], target, log, env)
                run([sys.executable, "tools/verify_typing.py"], target, log, env)
    (evidence / "inputs.json").write_text(json.dumps(fingerprints, indent=2) + "\n")
    (evidence / "changes.json").write_text(json.dumps(counts, indent=2) + "\n")
    print(json.dumps(counts, indent=2))


if __name__ == "__main__":
    main()
