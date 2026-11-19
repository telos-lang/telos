"""Focused validation of independently authored future production manifests."""

import json
from pathlib import Path
import unittest

from research.paper.probes.evidence.validate_typed_interception_manifest import (
    validate_manifest,
)


MANIFEST_DIR = Path(__file__).with_name("future-manifests")


class FutureTypedInterceptionManifestTests(unittest.TestCase):
    def test_every_future_manifest_is_schema3_and_self_consistent(self):
        paths = sorted(MANIFEST_DIR.glob("*.json"))
        self.assertTrue(paths)
        for path in paths:
            with self.subTest(path=path.name):
                document = json.loads(path.read_text(encoding="utf-8"))
                self.assertEqual(document["schema_version"], 3)
                self.assertFalse(document.get("template_only", False))
                self.assertTrue(validate_manifest(document))

    def test_future_manifest_names_cover_required_open_cases(self):
        names = {path.name for path in MANIFEST_DIR.glob("*.json")}
        self.assertTrue(
            {
                "site-arm-pack-separation.json",
                "transform-nonidentity-fa.json",
                "mapped-provenance-collision.json",
                "rest-exact-selectors.json",
                "checked-boundary.json",
                "proceed-more-specific.json",
            }
            <= names
        )


if __name__ == "__main__":
    unittest.main()
