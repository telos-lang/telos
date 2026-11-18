"""Run named P3 test modules from the probes root under ``python3 -I``.

Usage (from research/paper/probes):
    python3 -I evidence/runs/2026-11-18-p3-model/run_tests.py MODULE...

Isolated mode drops the script and working directories from sys.path, so the
probes root is inserted explicitly.  Tests run sequentially (one worker).
"""

import sys
import unittest
from pathlib import Path

PROBES = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(PROBES))

suite = unittest.defaultTestLoader.loadTestsFromNames(sys.argv[1:])
result = unittest.TextTestRunner(verbosity=2, stream=sys.stdout).run(suite)
sys.exit(0 if result.wasSuccessful() else 1)
