"""Hand-authored controls for the trace checker; none have been executed."""
import copy
import unittest

from trace_oracle import TraceError, check


def fixture():
    old = {"arm": "animal-arm", "body": "body-0", "result_tags": ["Description"]}
    new = {"arm": "dog-arm", "body": "body-1", "result_tags": ["DogDescription"]}
    events = [
        {"event": "enter", "call": "report-frame", "code": "report", "digest": "unchanged-report"},
        {"event": "operands", "send": "s0", "call": "report-frame", "query": "module.describe(Dog)",
         "site": "describe-site"},
        {"event": "capture", "send": "s0", "world": "w0"},
        {"event": "lookup", "send": "s0", "world": "w0"},
        {"event": "publish", "world": "w1"},
        {"event": "applicability", "send": "s0", "world": "w0"},
        {"event": "select", "send": "s0", "world": "w0", "arm": "animal-arm"},
        {"event": "bind", "send": "s0", "world": "w0", "body": "body-0"},
        {"event": "return", "send": "s0", "result_tag": "Description"},
        {"event": "operands", "send": "s1", "call": "report-frame", "query": "module.describe(Dog)",
         "site": "describe-site"},
        {"event": "capture", "send": "s1", "world": "w1"},
        {"event": "lookup", "send": "s1", "world": "w1"},
        {"event": "applicability", "send": "s1", "world": "w1"},
        {"event": "select", "send": "s1", "world": "w1", "arm": "dog-arm"},
        {"event": "bind", "send": "s1", "world": "w1", "body": "body-1"},
        {"event": "return", "send": "s1", "result_tag": "DogDescription"},
        {"event": "reject", "world": "bad"},
        {"event": "exit", "call": "report-frame"},
    ]
    for seq, event in enumerate(events):
        event["seq"] = seq
    return {"schema": 1, "complete": True, "initial_world": "w0", "code": {"report": "unchanged-report"},
            "contracts": {"report": {"describe-site": {"query": "module.describe(Dog)",
                            "allowed_results": ["Description", "DogDescription"]}}},
            "worlds": {"w0": {"admissible": True, "queries": {"module.describe(Dog)": old}},
                       "w1": {"admissible": True, "queries": {"module.describe(Dog)": new}},
                       "bad": {"admissible": False, "queries": {}}}, "events": events}


class TraceTests(unittest.TestCase):
    def test_valid_old_activation_and_captured_old_send(self):
        self.assertEqual(check(fixture())["cross_publication_sends"], 1)

    def test_mutants_are_detected(self):
        mutants = [(5, "world", "w1"), (10, "world", "w0"),
                   (13, "arm", "animal-arm"), (14, "body", "body-0"),
                   (15, "result_tag", "Socket"), (4, "world", "bad"),
                   (0, "digest", "recompiled-report"), (7, "seq", 999)]
        for index, field, value in mutants:
            with self.subTest(index=index, field=field):
                doc = copy.deepcopy(fixture())
                doc["events"][index][field] = value
                with self.assertRaises(TraceError):
                    check(doc)

    def test_truncation_and_empty_traces_are_not_success(self):
        doc = fixture()
        doc["events"] = []
        with self.assertRaises(TraceError):
            check(doc)

    def test_missing_code_cannot_match_a_null_digest(self):
        doc = fixture()
        doc["events"][0].update(code="unknown", digest=None)
        with self.assertRaises(TraceError):
            check(doc)

    def test_trace_cannot_widen_manifest_result_contract(self):
        doc = fixture()
        doc["events"][9]["allowed_results"] = ["Socket"]
        doc["events"][15]["result_tag"] = "Socket"
        with self.assertRaises(TraceError):
            check(doc)
        doc = fixture()
        doc["complete"] = False
        with self.assertRaises(TraceError):
            check(doc)


if __name__ == "__main__":
    unittest.main()
