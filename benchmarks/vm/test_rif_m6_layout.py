"""Deterministic tests of the benchmark admission protocol; no guest timing."""
import copy
import runpy
from pathlib import Path
import unittest

RUNNER = runpy.run_path(str(Path(__file__).with_name("rif-m6-layout.py")))


class ParityAdmissionTests(unittest.TestCase):
    def setUp(self):
        self.arms = {label: {key: f"{label}-{key}" for key in RUNNER["PROVENANCE_KEYS"]}
                     for label in ("base", "layout", "rif", "previous")}
        rows = RUNNER["ROWS"]
        self.parity = {label: [
            {"manifest": rows["genericDispatchControl"], "filter": "genericDispatchControlParity",
             "stdout": "lib: 1 passed, 0 failed, 0 skipped, 0 filtered out"},
            {"manifest": rows["pricingEnterpriseBatch"], "filter": None,
             "stdout": "lib: 84 passed, 0 failed, 0 skipped, 3 filtered out"},
        ] for label in self.arms}
        self.certificate = {"mode": "parity_only", "arms": copy.deepcopy(self.arms), "parity": self.parity}

    def test_valid_certificate(self):
        self.assertEqual(RUNNER["validate_parity"](self.certificate, self.arms), self.parity)

    def test_changed_provenance(self):
        for key in RUNNER["PROVENANCE_KEYS"]:
            with self.subTest(key=key):
                bad = copy.deepcopy(self.certificate)
                bad["arms"]["rif"][key] = "changed"
                with self.assertRaises(RuntimeError):
                    RUNNER["validate_parity"](bad, self.arms)

    def test_missing_or_duplicate_parity_record(self):
        for mode in ("missing", "duplicate"):
            with self.subTest(mode=mode):
                bad = copy.deepcopy(self.certificate)
                rows = bad["parity"]["rif"]
                if mode == "missing":
                    rows.pop()
                else:
                    rows.append(copy.deepcopy(rows[0]))
                with self.assertRaises(RuntimeError):
                    RUNNER["validate_parity"](bad, self.arms)

    def test_failed_or_skipped_test(self):
        for output in ("83 passed, 1 failed, 0 skipped,", "83 passed, 0 failed, 1 skipped,"):
            with self.subTest(output=output):
                bad = copy.deepcopy(self.certificate)
                bad["parity"]["rif"][1]["stdout"] = output
                with self.assertRaises(RuntimeError):
                    RUNNER["validate_parity"](bad, self.arms)

    def test_smoke_is_not_parity_certificate(self):
        self.certificate["mode"] = "smoke_not_timing_evidence"
        with self.assertRaises(RuntimeError):
            RUNNER["validate_parity"](self.certificate, self.arms)

    def test_missing_arm(self):
        for key in ("arms", "parity"):
            with self.subTest(key=key):
                bad = copy.deepcopy(self.certificate)
                del bad[key]["rif"]
                with self.assertRaises(RuntimeError):
                    RUNNER["validate_parity"](bad, self.arms)

    def test_merge_disjoint_certificates(self):
        groups = (("base", "rif"), ("layout",), ("previous",))
        certificates = [{"mode": "parity_only", "arms": {k: self.arms[k] for k in group},
                         "parity": {k: self.parity[k] for k in group}} for group in groups]
        self.assertEqual(RUNNER["merge_parity"](certificates, self.arms), self.parity)
        for invalid in (certificates[:-1], certificates + certificates[:1]):
            with self.assertRaises(RuntimeError):
                RUNNER["merge_parity"](invalid, self.arms)


class PairedTimingTests(unittest.TestCase):
    def test_pair_ratios_and_signs(self):
        rows = RUNNER["ROWS"]
        records = [{"row": row, "rep": rep, "arm": arm, "ns_per_iter": time}
                   for row in rows for rep, pair in enumerate(((100, 90), (200, 220), (300, 300)))
                   for arm, time in zip(("base", "rif"), pair)]
        for row in rows:
            result = RUNNER["paired_summary"](records, ["base", "rif"])[row]["rif_vs_base"]
            self.assertEqual(result["ratios"], [0.9, 1.1, 1.0])
            self.assertEqual(result["median_ratio"], 1.0)
            self.assertEqual((result["faster_pairs"], result["slower_pairs"], result["equal_pairs"]), (1, 1, 1))
        for invalid in (records[:-1], records + records[:1]):
            with self.assertRaises(RuntimeError):
                RUNNER["paired_summary"](invalid, ["base", "rif"])


if __name__ == "__main__":
    unittest.main()
