#!/usr/bin/env python3
"""Run the real strict instrument or bus sources in a minimal artifact world.

The isolated producer removes unrelated modules, never replaces implementation
logic. A failed publication or missing runtime marker fails the gate.
"""
from pathlib import Path
import argparse
import os
import shutil
import subprocess
import tempfile

PACKAGE = Path(__file__).resolve().parents[2]
REPO = PACKAGE.parents[1]
ARCHON = Path(os.environ.get("ARCHON_BIN", REPO / "target/debug/archon")).resolve()

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("domain", choices=["testing", "buses", "contracts", "inspector", "multimethod", "instruments"], default="testing", nargs="?")
args = parser.parse_args()
is_testing = args.domain == "testing"

with tempfile.TemporaryDirectory(prefix="weave-public-gate-") as directory:
    root = Path(directory)
    files = ["errors.telos", "support/packs.telos", "support/viewer.telos"]
    modules = {
        "support/.telos": (
            "expose .packs\nexpose .viewer\n"
            "from .packs import Packs\nfrom .viewer import Viewer\nexport Packs, Viewer\n"
        )
    }
    if is_testing:
        files += ["testing/checked.telos", "support/exact_route.telos"]
        modules["support/.telos"] = "expose .exact_route\n" + modules["support/.telos"]
        modules[".telos"] = (
            "expose .errors\nexpose .support\nexpose .testing\n"
            "from .testing import Stub, Mock\nexport Stub, Mock\n"
        )
        modules["testing/.telos"] = (
            "expose .checked\nfrom .checked import Stub, Mock\nexport Stub, Mock\n"
        )
        markers = ["checked-stub", "family-stub", "strict-mock", "strict-stub"]
    elif args.domain == "instruments":
        files += [
            "instruments.telos", "intercept/memoize.telos", "intercept/selection.telos",
            "testing/doubles.telos", "testing/tape.telos", "support/attempt.telos",
            "support/lru.telos", "support/lists.telos",
        ]
        modules["support/.telos"] = (
            "expose .attempt\nexpose .packs\nexpose .viewer\nexpose .lru\nexpose .lists\n"
            "from .attempt import Attempt\nfrom .packs import Packs\nfrom .viewer import Viewer\n"
            "from .lru import Lru\nexport Attempt, Packs, Viewer, Lru\n"
        )
        modules[".telos"] = (
            "expose .errors\nexpose .support\nexpose .intercept\nexpose .testing\nexpose .instruments\n"
            "from .intercept.memoize import MemoPolicy\n"
            "from .instruments import Memoization, Spy, Recorder\n"
            "export MemoPolicy, Memoization, Spy, Recorder\n"
        )
        modules["intercept/.telos"] = "expose .memoize\nexpose .selection\n"
        modules["testing/.telos"] = "expose .doubles\nexpose .tape\n"
        markers = ["memoization-instrument", "spy-instrument", "recorder-instrument"]
    elif args.domain == "contracts":
        files += ["intercept/contracts.telos", "intercept/selection.telos", "support/exact_route.telos"]
        modules["support/.telos"] = "expose .exact_route\n" + modules["support/.telos"]
        modules[".telos"] = (
            "expose .errors\nexpose .support\nexpose .intercept\nexpose .composition\n"
            "from .intercept import ContractSet, ContractPolicy, Contracts\n"
            "from .composition import Decorator, Composition, compose(_, _), weave(_), weave(_, _)\n"
            "export ContractSet, ContractPolicy, Contracts, Decorator, Composition, compose(_, _), weave(_), weave(_, _)\n"
        )
        modules["intercept/.telos"] = (
            "expose .contracts\nexpose .selection\n"
            "from .contracts import ContractSet, ContractPolicy, Contracts\n"
            "export ContractSet, ContractPolicy, Contracts\n"
        )
        markers = ["checked-contracts", "permissive-contracts", "nested-contracts"]
    elif args.domain == "inspector":
        files += ["mirror/snapshot.telos", "mirror/type_text.telos", "support/attempt.telos"]
        modules["support/.telos"] = (
            "expose .attempt\nexpose .packs\nexpose .viewer\n"
            "from .attempt import Attempt\nfrom .packs import Packs\nfrom .viewer import Viewer\n"
            "export Attempt, Packs, Viewer\n"
        )
        modules[".telos"] = (
            "expose .errors\nexpose .support\nexpose .mirror\n"
            "from .mirror import Inspector, Snapshot, SnapshotDiff\n"
            "export Inspector, Snapshot, SnapshotDiff\n"
        )
        modules["mirror/.telos"] = (
            "expose .snapshot\nexpose .type_text\n"
            "from .snapshot import Inspector, Snapshot, SnapshotDiff\n"
            "export Inspector, Snapshot, SnapshotDiff\n"
        )
        markers = ["inspector-active", "inspector-budget"]
    elif args.domain == "multimethod":
        files += ["dispatch/multimethod.telos", "mirror/type_text.telos"]
        modules[".telos"] = (
            "expose .errors\nexpose .support\nexpose .dispatch\nexpose .mirror\n"
            "from .dispatch import Multimethod\nexport Multimethod\n"
        )
        modules["dispatch/.telos"] = "expose .multimethod\nfrom .multimethod import Multimethod\nexport Multimethod\n"
        modules["mirror/.telos"] = "expose .type_text\n"
        markers = ["pack-multimethod", "multimethod-cache", "multimethod-compatibility"]
    else:
        files += [
            "dispatch/buses.telos", "dispatch/registry.telos", "support/lru.telos",
            "mirror/method_index.telos", "mirror/type_text.telos",
        ]
        modules["support/.telos"] = (
            "expose .packs\nexpose .viewer\nexpose .lru\n"
            "from .packs import Packs\nfrom .viewer import Viewer\nfrom .lru import Lru\n"
            "export Packs, Viewer, Lru\n"
        )
        modules[".telos"] = (
            "expose .errors\nexpose .support\nexpose .mirror\nexpose .dispatch\n"
            "from .dispatch import Command, CommandBus, EventBus, Handles, handles\n"
            "export Command, CommandBus, EventBus, Handles, handles\n"
        )
        modules["dispatch/.telos"] = (
            "expose .registry\nexpose .buses\nfrom .registry import Handles, handles\n"
            "from .buses import Command, CommandBus, EventBus\n"
            "export Handles, handles, Command, CommandBus, EventBus\n"
        )
        modules["mirror/.telos"] = "expose .method_index\nexpose .type_text\n"
        markers = ["command-bus", "event-bus", "bus-lifecycle", "registry-legacy", "lru-regression", "method-index"]

    for file in files:
        dest = root / "src" / file
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(PACKAGE / "src" / file, dest)
    for file, contents in modules.items():
        dest = root / "src" / file
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(contents)
    if args.domain == "contracts":
        # Use the real binary algebra and checked-contract conformance, not a
        # test-only duplicate. Other policy engines are deliberately excluded.
        composition = (PACKAGE / "src/composition.telos").read_text()
        algebra = composition[composition.index("// A typed reusable behavior"):
                              composition.index("impl<S> Decorator<S> for RetryPolicy")]
        conformance = composition[composition.index("impl<S> Decorator<S> for ContractSet<S>"):
                                   composition.index("impl<S> Decorator<S> for QuotaPolicy")]
        (root / "src/composition.telos").write_text(
            "from universe.proxy import Proxy\nfrom universe.callable.dispatch import Protocol\n"
            "from .intercept.contracts import ContractSet, Contracts\n\n" + algebra + conformance
        )
    (root / "examples").mkdir()
    (root / "examples" / ".telos").write_text("expose .main\n")
    shutil.copy2(PACKAGE / "probes" / "public_instruments" / f"{args.domain}.telos",
                 root / "examples" / "main.telos")
    (root / "Archon.toml").write_text(
        '[package]\nname = "weave-composable-api"\nnamespace = "weave_composable_api"\n'
        'version = "0.1.0"\n\n[lib]\n\n[examples]\nnamespace = "public_gate_examples"\n'
        '\n[[example]]\nname = "gate"\nentry = "public_gate_examples.main"\n'
    )
    result = subprocess.run(
        [str(ARCHON), "run", "--toolchain", str(REPO), "--manifest-path",
         str(root / "Archon.toml"), "--example", "gate", "--plain", "--diagnostic-detail", "compact"],
        text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    )
    print(result.stdout, end="")
    if result.returncode:
        raise SystemExit(result.returncode)
    for marker in markers:
        if f"##probe {marker} pass" not in result.stdout:
            raise SystemExit(f"Missing success marker: {marker}")
