"""Authored controls for model-derived trace vectors. Not run here."""

import unittest

from .trace_vectors import paper_trace_document


class TraceVectorTests(unittest.TestCase):
    def test_paper_trace_has_one_send_straddling_publication_and_one_fresh_send(self):
        document = paper_trace_document()
        events = document["events"]

        captures = {
            event["send"]: event["world"]
            for event in events
            if event["event"] == "capture"
        }
        self.assertEqual(captures["s0"], "W0")
        self.assertEqual(captures["s1"], "W1")

        publish_index = next(
            index
            for index, event in enumerate(events)
            if event["event"] == "publish"
        )
        first_lookup_index = next(
            index
            for index, event in enumerate(events)
            if event["event"] == "lookup" and event["send"] == "s0"
        )
        first_applicability_index = next(
            index
            for index, event in enumerate(events)
            if event["event"] == "applicability" and event["send"] == "s0"
        )
        self.assertLess(first_lookup_index, publish_index)
        self.assertLess(publish_index, first_applicability_index)

        first_select = next(
            event
            for event in events
            if event["event"] == "select" and event["send"] == "s0"
        )
        second_select = next(
            event
            for event in events
            if event["event"] == "select" and event["send"] == "s1"
        )
        self.assertEqual(first_select["world"], "W0")
        self.assertEqual(first_select["arm"], "describe-old-arm")
        self.assertEqual(second_select["world"], "W1")
        self.assertEqual(second_select["arm"], "describe-dog-arm")

    def test_trace_marks_widening_candidate_rejected_and_never_published(self):
        document = paper_trace_document()
        events = document["events"]
        published = {
            event["world"]
            for event in events
            if event["event"] == "publish"
        }
        rejected = {
            event["world"]
            for event in events
            if event["event"] == "reject"
        }
        self.assertIn("W1", published)
        self.assertIn("Wbad", rejected)
        self.assertNotIn("Wbad", published)
        self.assertFalse(document["worlds"]["Wbad"]["admissible"])

    def test_trace_keeps_old_caller_code_identity(self):
        document = paper_trace_document()
        enter = next(
            event
            for event in document["events"]
            if event["event"] == "enter"
        )
        self.assertEqual(enter["code"], "report-code")
        self.assertEqual(enter["digest"], "report-unchanged-digest")
        self.assertEqual(
            document["code"]["report-code"],
            "report-unchanged-digest",
        )


if __name__ == "__main__":
    unittest.main()
