"""Focused controls for typed-interception evidence authority roles."""

import unittest

from .interception_evidence_roles import (
    EvidenceRole,
    facts,
    role_model_is_coherent,
    unsafe_collapsed_facts,
)


class EvidenceRoleSeparationTests(unittest.TestCase):
    def test_every_role_is_a_callsite(self):
        self.assertTrue(
            all(facts(role).callsite for role in EvidenceRole)
        )

    def test_checked_site_is_not_a_proven_call(self):
        row = facts(EvidenceRole.CHECKED_SITE)
        self.assertTrue(row.callsite)
        self.assertFalse(row.call)

    def test_proven_call_is_not_an_arm(self):
        row = facts(EvidenceRole.PROVEN_SITE)
        self.assertTrue(row.call)
        self.assertFalse(row.arm_of)

    def test_arm_evidence_does_not_imply_proven_call(self):
        for role in (
            EvidenceRole.DECLARED_ARM,
            EvidenceRole.SELECTED_ARM,
            EvidenceRole.MAPPED_DECLARED_ARM,
            EvidenceRole.MAPPED_SELECTED_ARM,
        ):
            with self.subTest(role=role):
                row = facts(role)
                self.assertTrue(row.arm_of)
                self.assertFalse(row.call)

    def test_intercepted_evidence_implies_arm_of(self):
        for role in EvidenceRole:
            row = facts(role)
            if row.intercepted:
                self.assertTrue(row.arm_of)

    def test_mapped_arm_provenance_does_not_imply_selection(self):
        declared = facts(EvidenceRole.MAPPED_DECLARED_ARM)
        selected = facts(EvidenceRole.MAPPED_SELECTED_ARM)
        self.assertTrue(declared.mapped_arm_of)
        self.assertFalse(declared.intercepted)
        self.assertTrue(selected.mapped_arm_of)
        self.assertTrue(selected.intercepted)

    def test_role_table_is_coherent(self):
        self.assertTrue(role_model_is_coherent())

    def test_collapse_mutant_forges_call_and_arm_authority(self):
        mutant = unsafe_collapsed_facts(EvidenceRole.CHECKED_SITE)
        self.assertTrue(mutant.call)
        self.assertTrue(mutant.arm_of)
        self.assertFalse(
            mutant.call and mutant.arm_of
            and role_model_is_coherent() is False
        )
        self.assertTrue(role_model_is_coherent())


if __name__ == "__main__":
    unittest.main()
