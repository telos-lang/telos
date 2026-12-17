"""Check diagnostic-specific negative controls; report exploratory probes separately."""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PYTHON = sys.executable

# Match diagnostic categories rather than treating an arbitrary nonzero exit as proof.
EXPECTED = {
    "mixed_pair.py": ({"arg-type", "return-value"}, {"reportArgumentType", "reportReturnType"}),
    "mixed_union.py": ({"return-value"}, {"reportReturnType"}),
    "wrong_operation.py": ({"return-value"}, {"reportReturnType"}),
    "wrong_deferred.py": ({"arg-type", "return-value"}, {"reportArgumentType", "reportReturnType"}),
    "unsupported_job.py": ({"call-overload"}, {"reportCallIssue", "reportArgumentType"}),
}


def run(module: str, *args: str) -> subprocess.CompletedProcess[str]:
    """Invoke a checker from the same environment as the runtime tests."""
    if module == "pyright" and args != ("--version",):
        args = ("--project", "typing_tests/pyrightconfig.json", "--pythonpath", PYTHON, *args)
    return subprocess.run(
        [PYTHON, "-m", module, *args], cwd=ROOT, text=True, capture_output=True, check=False
    )


def main() -> None:
    """Require each expected negative to fail for its intended reason."""
    for name, (mypy_codes, pyright_codes) in EXPECTED.items():
        path = f"typing_tests/negative/{name}"
        mypy = run("mypy", "--no-error-summary", path)
        lines = [line for line in mypy.stdout.splitlines() if ": error:" in line]
        assert mypy.returncode == 1 and lines, (path, mypy.stdout, mypy.stderr)
        assert all(
            path in line and any(f"[{code}]" in line for code in mypy_codes) for line in lines
        ), (path, lines)
        print(f"EXPECTED REJECT mypy: {name}")
        print(mypy.stdout.strip())

        pyright = run("pyright", "--outputjson", path)
        assert pyright.returncode == 1, (path, pyright.stdout, pyright.stderr)
        report = json.loads(pyright.stdout)
        errors = [d for d in report["generalDiagnostics"] if d["severity"] == "error"]
        assert errors and all(
            Path(d["file"]).name == name and d.get("rule") in pyright_codes for d in errors
        ), (path, errors)
        print(f"EXPECTED REJECT pyright: {name}")
        for error in errors:
            print(error["rule"], error["message"])

    for checker in ("mypy", "pyright"):
        version = run(checker, "--version")
        assert version.returncode == 0, version.stderr
        print(version.stdout.strip())

    for path in sorted((ROOT / "typing_tests/probes").glob("*.py")):
        for checker in ("mypy", "pyright"):
            result = run(checker, str(path.relative_to(ROOT)))
            if result.returncode not in (0, 1):
                raise RuntimeError((checker, path.name, result.stdout, result.stderr))
            print(f"PROBE {checker}: {path.name}: exit={result.returncode}")
            print(result.stdout.strip())
            if result.stderr:
                print(result.stderr.strip())

    witness = subprocess.run(
        [PYTHON, "typing_tests/probes/inconsistent_overload.py"],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=True,
    )
    assert witness.stdout.splitlines() == [
        "Expression overload actually returned: StatementArtifact",
        "Statement overload actually returned: ExpressionArtifact",
    ], witness.stdout
    print(witness.stdout.strip())


if __name__ == "__main__":
    main()
