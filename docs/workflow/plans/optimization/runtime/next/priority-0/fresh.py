"""Copy frozen guest inputs with resolved locks and no mutable package state."""
from pathlib import Path
import os
import shutil
import sys

base = Path(os.environ["CARGO_TARGET_DIR"]).resolve().parent


def generated(parent, names):
    return [n for n in names if n == ".telos" and (Path(parent) / n).is_dir()]


new = base / sys.argv[1]
assert not new.exists()
shutil.copytree(base / "guests", new, ignore=generated)
