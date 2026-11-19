"""Focused explicit-forward confused-deputy controls."""

import unittest

from .interception_forward_authority import (
    GrantOrigin,
    TargetGrant,
    can_forward,
    can_proceed,
    forward_authority,
    proceed_authority,
    unsafe_forward_authority_using_any_target_grant,
)


class ExplicitForwardAuthorityTests(unittest.TestCase):
    def setUp(self):
        self.hidden = TargetGrant(
            "hidden",
            GrantOrigin.HIDDEN_CREATOR,
        )
        self.explicit = TargetGrant(
            "other",
            GrantOrigin.EXPLICIT_TARGET,
        )

    def test_proceed_may_spend_hidden_creator_grant(self):
        grants = (self.hidden,)
        self.assertTrue(can_proceed("hidden", grants))
        self.assertEqual(
            proceed_authority("hidden", grants),
            (self.hidden,),
        )

    def test_forward_to_other_target_cannot_spend_hidden_creator_grant(self):
        grants = (self.hidden,)
        self.assertFalse(can_forward("other", grants))
        self.assertEqual(forward_authority("other", grants), ())

    def test_forward_to_hidden_target_still_requires_explicit_target_grant(self):
        grants = (self.hidden,)
        self.assertFalse(can_forward("hidden", grants))

        explicit_hidden = TargetGrant(
            "hidden",
            GrantOrigin.EXPLICIT_TARGET,
        )
        grants = (self.hidden, explicit_hidden)
        self.assertTrue(can_forward("hidden", grants))
        self.assertEqual(
            forward_authority("hidden", grants),
            (explicit_hidden,),
        )

    def test_forward_filters_unrelated_explicit_grants(self):
        grants = (
            self.hidden,
            self.explicit,
            TargetGrant("third", GrantOrigin.EXPLICIT_TARGET),
        )
        self.assertEqual(
            forward_authority("other", grants),
            (self.explicit,),
        )

    def test_hidden_grant_never_appears_in_forward_authority(self):
        grants = (
            self.hidden,
            TargetGrant("hidden", GrantOrigin.EXPLICIT_TARGET),
            self.explicit,
        )
        for target in ("hidden", "other", "missing"):
            self.assertTrue(
                all(
                    grant.origin is GrantOrigin.EXPLICIT_TARGET
                    for grant in forward_authority(target, grants)
                )
            )

    def test_target_only_mutant_leaks_hidden_creator_authority(self):
        grants = (self.hidden,)
        self.assertEqual(
            unsafe_forward_authority_using_any_target_grant(
                "hidden",
                grants,
            ),
            (self.hidden,),
        )
        self.assertEqual(forward_authority("hidden", grants), ())


if __name__ == "__main__":
    unittest.main()
