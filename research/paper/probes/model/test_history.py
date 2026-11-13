import unittest

from .history import run_history


class HistoryTests(unittest.TestCase):
    def test_seeded_history_has_only_expected_accepts_and_rejections(self):
        result = run_history(seed=271828, steps=32)
        replay = run_history(seed=271828, steps=32)
        self.assertEqual(result["steps"], 32)
        self.assertEqual(result, replay)
        self.assertGreater(result["accepted_covariant_edits"], 0)
        self.assertGreater(result["rejected_widening_edits"], 0)
        self.assertEqual(
            result["accepted_covariant_edits"] + result["rejected_widening_edits"], 32
        )


if __name__ == "__main__":
    unittest.main()
