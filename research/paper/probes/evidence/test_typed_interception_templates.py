"""Regression guards for canonical typed-interception evidence templates."""

import json
from pathlib import Path
import unittest


HERE = Path(__file__).parent
PRE_RATIFICATION_FIELDS = {
    "arm",
    "entry_target_arm",
    "handler_mode",
    "handler_result_bound",
    "caller_result_type",
    "rekey_arm",
}


class TypedInterceptionTemplateTests(unittest.TestCase):
    def test_manifest_template_is_schema3_and_uses_ratified_fields(self):
        document = json.loads(
            (HERE / "typed-interception-manifest-template.json").read_text(
                encoding="utf-8"
            )
        )
        self.assertEqual(document["schema_version"], 3)
        self.assertTrue(document["template_only"])
        call = next(iter(document["calls"].values()))
        self.assertIn("site", call)
        self.assertIn("site_mode", call)
        self.assertIn("exposed_arm", call)
        self.assertIn("source_arm", call)
        self.assertIn("transform", call)
        self.assertFalse(PRE_RATIFICATION_FIELDS & set(call))

    def test_trace_template_is_schema3(self):
        document = json.loads(
            (HERE / "typed-interception-trace-template.json").read_text(
                encoding="utf-8"
            )
        )
        self.assertEqual(document["schema_version"], 3)
        self.assertTrue(document["template_only"])
        self.assertEqual(document["events"], [])


if __name__ == "__main__":
    unittest.main()
