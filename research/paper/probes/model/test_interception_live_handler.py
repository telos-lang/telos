"""Focused controls for live semantic handler requirement resolution."""

import unittest

from .interception_live_handler import (
    HandlerImplementation,
    HandlerRequirement,
    HandlerWorld,
    create_live_proxy,
    invoke_live_handler,
    unsafe_create_frozen_proxy,
    unsafe_invoke_by_selector_text,
    unsafe_invoke_frozen_handler,
)


class LiveHandlerRequirementTests(unittest.TestCase):
    def setUp(self):
        self.requirement = HandlerRequirement(
            package="universe::interception",
            trait="Intercept",
            surface="Protocol::Builder",
            method="intercept",
        )
        self.v0 = HandlerImplementation(
            implementation_id="handler-v0",
            requirement=self.requirement,
            body_id="body-v0",
        )
        self.v1 = HandlerImplementation(
            implementation_id="handler-v1",
            requirement=self.requirement,
            body_id="body-v1",
        )
        self.world0 = HandlerWorld("W0", (self.v0,))
        self.world1 = HandlerWorld("W1", (self.v1,))

    def test_proxy_retains_requirement_not_creation_time_body(self):
        proxy = create_live_proxy(
            self.world0,
            proxy_id="p",
            requirement=self.requirement,
        )
        self.assertEqual(proxy.requirement, self.requirement)
        self.assertFalse(hasattr(proxy, "captured_implementation"))

    def test_existing_proxy_observes_current_world_override(self):
        proxy = create_live_proxy(
            self.world0,
            proxy_id="p",
            requirement=self.requirement,
        )

        before = invoke_live_handler(self.world0, proxy)
        after = invoke_live_handler(self.world1, proxy)

        self.assertTrue(before.ok)
        self.assertTrue(after.ok)
        self.assertEqual(before.body_id, "body-v0")
        self.assertEqual(after.body_id, "body-v1")
        self.assertNotEqual(
            before.implementation_id,
            after.implementation_id,
        )

    def test_frozen_body_mutant_stays_on_creation_time_handler(self):
        proxy = unsafe_create_frozen_proxy(
            self.world0,
            proxy_id="p",
            requirement=self.requirement,
        )

        current = invoke_live_handler(
            self.world1,
            create_live_proxy(
                self.world0,
                proxy_id="live",
                requirement=self.requirement,
            ),
        )
        mutant = unsafe_invoke_frozen_handler(self.world1, proxy)

        self.assertEqual(current.body_id, "body-v1")
        self.assertEqual(mutant.body_id, "body-v0")
        self.assertNotEqual(mutant.body_id, current.body_id)

    def test_current_world_missing_requirement_fails_instead_of_reusing_old_body(self):
        proxy = create_live_proxy(
            self.world0,
            proxy_id="p",
            requirement=self.requirement,
        )
        missing = HandlerWorld("Wmissing", ())

        result = invoke_live_handler(missing, proxy)

        self.assertFalse(result.ok)
        self.assertEqual(
            result.reasons,
            ("HANDLER_REQUIREMENT_NOT_UNIQUELY_RESOLVED",),
        )

    def test_requirement_identity_distinguishes_same_selector_text(self):
        other_requirement = HandlerRequirement(
            package="other::interception",
            trait="Intercept",
            surface="Protocol::Other",
            method="intercept",
        )
        other = HandlerImplementation(
            implementation_id="other",
            requirement=other_requirement,
            body_id="other-body",
            selector_text="around",
        )
        world = HandlerWorld("W-ambiguous-text", (self.v1, other))
        proxy = create_live_proxy(
            self.world0,
            proxy_id="p",
            requirement=self.requirement,
        )

        semantic = invoke_live_handler(world, proxy)
        text_lookup = unsafe_invoke_by_selector_text(world, proxy)

        self.assertTrue(semantic.ok)
        self.assertEqual(semantic.body_id, "body-v1")
        self.assertFalse(text_lookup.ok)
        self.assertEqual(
            text_lookup.reasons,
            ("HANDLER_SELECTOR_TEXT_LOOKUP_AMBIGUOUS_OR_MISSING",),
        )

    def test_duplicate_current_requirement_is_not_arbitrarily_chosen(self):
        duplicate = HandlerImplementation(
            implementation_id="handler-v1-duplicate",
            requirement=self.requirement,
            body_id="body-v1-duplicate",
        )
        world = HandlerWorld("Wduplicate", (self.v1, duplicate))
        proxy = create_live_proxy(
            self.world0,
            proxy_id="p",
            requirement=self.requirement,
        )

        result = invoke_live_handler(world, proxy)

        self.assertFalse(result.ok)
        self.assertEqual(
            result.reasons,
            ("HANDLER_REQUIREMENT_NOT_UNIQUELY_RESOLVED",),
        )


if __name__ == "__main__":
    unittest.main()
