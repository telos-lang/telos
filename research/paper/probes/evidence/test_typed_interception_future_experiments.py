"""Focused validation of typed-interception multi-phase experiment plans."""

import json
from pathlib import Path
import unittest

from research.paper.probes.evidence.validate_typed_interception_experiment_plan import (
    validate_plan,
)


PLAN_DIR = Path(__file__).with_name("future-experiments")


class FutureTypedInterceptionExperimentTests(unittest.TestCase):
    def test_every_future_experiment_is_valid_and_not_template_only(self):
        paths = sorted(PLAN_DIR.glob("*.json"))
        self.assertTrue(paths)
        for path in paths:
            with self.subTest(path=path.name):
                document = json.loads(path.read_text(encoding="utf-8"))
                self.assertEqual(document["schema_version"], 1)
                self.assertFalse(document.get("template_only", False))
                self.assertTrue(validate_plan(document))

    def test_future_experiment_set_covers_open_multiphase_cases(self):
        names = {path.name for path in PLAN_DIR.glob("*.json")}
        self.assertTrue(
            {
                "live-proceed-world.json",
                "live-handler-override.json",
                "explicit-forward-authority.json",
                "artifact-roundtrip.json",
                "structural-surface-selection.json",
            }
            <= names
        )


if __name__ == "__main__":
    unittest.main()
