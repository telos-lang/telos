#!/usr/bin/env python3
"""Artifact/runtime gate for the actual composition algebra, without unrelated package modules."""
from pathlib import Path
import os
import subprocess
import tempfile

PACKAGE = Path(__file__).resolve().parents[2]
REPO = PACKAGE.parents[1]
ARCHON = Path(os.environ.get("ARCHON_BIN", REPO / "target/debug/archon")).resolve()
FIXTURES = PACKAGE / "probes" / "composition_core"
source = (PACKAGE / "src" / "composition.telos").read_text()
# Explicit boundaries prevent the test from silently drifting into a duplicate implementation.
start = source.index("// A typed reusable behavior")
end = source.index("impl<S> Decorator<S> for RetryPolicy")
core = source[start:end]
producer = (FIXTURES / "producer.telos").read_text()
i = producer.index("data Pass()")
with tempfile.TemporaryDirectory(prefix="weave-core-gate-") as directory:
    root = Path(directory)
    (root / "src").mkdir()
    (root / "examples").mkdir()
    (root / "src" / "core.telos").write_text(producer[:i] + core + producer[i:])
    (root / "src" / ".telos").write_text(
        "expose .core\n"
        "from .core import Decorator, Composition, PassPolicy, Mark, compose(_, _), weave(_), weave(_, _)\n"
        "export Decorator, Composition, PassPolicy, Mark, compose(_, _), weave(_), weave(_, _)\n"
    )
    (root / "examples" / ".telos").write_text("expose .main\n")
    (root / "examples" / "main.telos").write_text((FIXTURES / "consumer.telos").read_text())
    (root / "Archon.toml").write_text(
        '[package]\nname = "composition-gate"\nnamespace = "composition_gate"\n'
        'version = "0.1.0"\n\n[lib]\n\n[examples]\nnamespace = "composition_gate_examples"\n'
        '\n[[example]]\nname = "gate"\nentry = "composition_gate_examples.main"\n'
    )
    result = subprocess.run(
        [str(ARCHON), "run", "--toolchain", str(REPO), "--manifest-path",
         str(root / "Archon.toml"), "--example", "gate", "--plain", "--diagnostic-detail", "compact"],
        text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    )
    print(result.stdout, end="")
    if result.returncode:
        raise SystemExit(result.returncode)
    for marker in ("##probe isolated-composition pass", "##probe isolated-mapped-composition pass"):
        if marker not in result.stdout:
            raise SystemExit(f"Missing success marker: {marker}")
