"""Unrun controls for the bounded abstract-object history checker."""
import unittest
from linearizability import check_history


def base():
    return {"schema": 1, "complete": True, "initial_world": "w0", "initial_generation": 0,
            "initial_dependencies": ["old"],
            "worlds": {"w0": {"valid": True, "satisfies": ["old", "new"]},
                       "w1": {"valid": True, "satisfies": ["old"]}}, "operations": []}


class HistoryTests(unittest.TestCase):
    def test_serial_registration_prevents_incompatible_publication(self):
        doc = base()
        doc["operations"] = [
            {"id": "load", "kind": "register", "start": 0, "end": 1, "add_dependencies": ["new"],
             "observed": {"status": "accepted", "generation": 1}},
            {"id": "pub", "kind": "publish", "start": 2, "end": 3, "world": "w1",
             "observed": {"status": "rejected", "generation": 1}}]
        self.assertEqual(check_history(doc)["status"], "linearizable")
        doc["operations"][1]["observed"] = {"status": "accepted", "generation": 2}
        self.assertEqual(check_history(doc)["status"], "nonlinearizable")

    def test_overlapping_stale_commit_has_a_legal_order(self):
        doc = base()
        doc["operations"] = [
            {"id": "pub", "kind": "publish", "start": 0, "end": 5, "world": "w1", "expected_generation": 0,
             "observed": {"status": "stale", "generation": 1}},
            {"id": "load", "kind": "register", "start": 1, "end": 3, "add_dependencies": ["new"],
             "observed": {"status": "accepted", "generation": 1}}]
        self.assertEqual(check_history(doc)["order"], ["load", "pub"])

    def test_latest_capture_after_commit(self):
        doc = base()
        doc["operations"] = [
            {"id": "pub", "kind": "publish", "start": 0, "end": 1, "world": "w1",
             "observed": {"status": "accepted", "generation": 1}},
            {"id": "read", "kind": "capture", "start": 2, "end": 3,
             "observed": {"world": "w0", "generation": 0}}]
        self.assertEqual(check_history(doc)["status"], "nonlinearizable")

    def test_empty_is_inconclusive(self):
        self.assertEqual(check_history(base())["status"], "inconclusive")


if __name__ == "__main__":
    unittest.main()
