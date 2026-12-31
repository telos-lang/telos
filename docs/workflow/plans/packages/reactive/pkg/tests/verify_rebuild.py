"""Check removal of a cached reactive.graph.computed selector against a cold build."""

from pathlib import Path
import os
import subprocess
import tempfile

from surfaces import ROOT, copy_provider


def main() -> int:
    archon = os.environ.get("ARCHON", str(ROOT / "target/debug/archon"))
    os.environ.setdefault("ARCHON_TOOLCHAIN", str(ROOT))

    def check(folder: Path, phase: str) -> bool:
        print(phase, flush=True)
        return subprocess.run([archon, "check", "--offline", "--color", "never"], cwd=folder).returncode == 0

    with tempfile.TemporaryDirectory(prefix="reactive-rebuild-") as temp:
        root = Path(temp)
        warm, cold = root / "warm", root / "cold"
        copy_provider(warm)
        copy_provider(cold)
        path = warm / "src/graph/computed.telos"
        final = path.read_text()
        insert = "  verify() -> Epoch {"
        assert final.count(insert) == 1
        path.write_text(final.replace(insert, "  verifyWith(_ flag: Bool) -> Epoch = self.verify()\n\n" + insert))
        if not check(warm, "Initial build with ComputedSlot.verifyWith(_)"):
            return 1
        path.write_text(final)
        assert path.read_bytes() == (cold / path.relative_to(warm)).read_bytes()
        warm_ok = check(warm, "Warm build after selector deletion")
        cold_ok = check(cold, "Cold build without the selector")
        return int(not (warm_ok and cold_ok))


if __name__ == "__main__":
    raise SystemExit(main())
