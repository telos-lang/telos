"""Authored bounded proxy/Proceed controls. Intentionally not executed here."""

import unittest

from .decisions import DecisionKind, ReasonCode
from .machine import Captured, Evaluate, StepKind, Value, program_step, publication_step
from .proxy import (
    ProceedPolicy,
    ProxyMemberSpec,
    begin_proxy_forward,
    capture_proceed,
    check_proxy_result,
    create_proxy,
    invoke_proceed,
    owner_for_proceed,
    owner_for_proxy,
)
from .retention import (
    add_owner,
    drop_owner,
    publish_retained,
    retention_from_configuration,
)
from .scenarios import build_paper_scenario


def make_proxy(scenario):
    created = create_proxy(
        scenario.initial_configuration,
        proxy_id="animal-proxy",
        target=Value("Dog", "dog"),
        static_receiver_bound="Animal",
        members=(
            ProxyMemberSpec(
                selector="describe",
                argument_bounds=(),
                result_bound="Text",
            ),
        ),
    )
    if not created.decision.accepted or created.proxy is None:
        raise AssertionError(
            "canonical proxy did not create: "
            + ",".join(created.decision.reasons)
        )
    return created.proxy


class ProxyModelTests(unittest.TestCase):
    def test_existing_proxy_stub_is_live_but_external_shape_is_frozen(self):
        scenario = build_paper_scenario()
        proxy = make_proxy(scenario)
        self.assertEqual(
            proxy.exposed_shape,
            (("describe", None, 0),),
        )

        before = begin_proxy_forward(
            scenario.initial_configuration,
            proxy,
            selector="describe",
        )
        self.assertTrue(before.decision.accepted)
        self.assertEqual(before.binding_id, "describe-old-binding")
        self.assertEqual(before.body_id, "describe-old-body")
        self.assertIsNotNone(before.configuration)
        assert before.configuration is not None
        self.assertIsInstance(before.configuration.control, Captured)
        assert isinstance(before.configuration.control, Captured)
        self.assertEqual(
            before.configuration.control.lease.world.resolved.world_id,
            "W0",
        )

        published = publication_step(
            scenario.initial_configuration,
            scenario.safe_candidate,
            scenario.safe_metadata,
            new_bodies=scenario.safe_new_bodies,
            new_registrations=scenario.safe_new_registrations,
        )
        self.assertTrue(published.decision.accepted)

        after = begin_proxy_forward(
            published.configuration,
            proxy,
            selector="describe",
        )
        self.assertTrue(after.decision.accepted)
        self.assertEqual(after.binding_id, "describe-dog-binding")
        self.assertEqual(after.body_id, "describe-dog-body")
        self.assertEqual(
            proxy.exposed_shape,
            (("describe", None, 0),),
        )

        not_exposed = begin_proxy_forward(
            published.configuration,
            proxy,
            selector="newTargetMember",
        )
        self.assertEqual(
            not_exposed.decision.kind,
            DecisionKind.REJECT,
        )
        self.assertIn(
            ReasonCode.PROXY_MEMBER_NOT_EXPOSED.value,
            not_exposed.decision.reasons,
        )

    def test_proxy_owner_retains_call_contract_after_old_caller_unloads(self):
        scenario = build_paper_scenario()
        proxy = make_proxy(scenario)

        state = retention_from_configuration(
            scenario.initial_configuration
        )
        state = drop_owner(state, "code:report-code")
        state = add_owner(state, owner_for_proxy(proxy))

        rejected = publish_retained(
            state,
            scenario.widening_candidate,
            scenario.widening_metadata,
            new_bodies=scenario.widening_new_bodies,
        )
        self.assertFalse(rejected.decision.accepted)
        self.assertIn(
            ReasonCode.RESULT_WIDENING.value,
            rejected.decision.reasons,
        )
        self.assertEqual(rejected.state, state)

    def test_proxy_result_boundary_preserves_stub_contract(self):
        scenario = build_paper_scenario()
        proxy = make_proxy(scenario)
        member = proxy.members[0]
        graph = scenario.initial_configuration.root.current.resolved.graph

        self.assertTrue(
            check_proxy_result(
                graph,
                member,
                Value("DogText", "compatible"),
            ).accepted
        )
        rejected = check_proxy_result(
            graph,
            member,
            Value("Socket", "wrong"),
        )
        self.assertEqual(rejected.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.PROXY_RESULT_MISMATCH.value,
            rejected.reasons,
        )

    def test_proceed_invoked_after_publication_starts_live_w1_send(self):
        scenario = build_paper_scenario()
        proxy = make_proxy(scenario)
        member = proxy.members[0]
        state = capture_proceed(
            token_id="proceed-1",
            member=member,
            receiver=proxy.target,
            arguments=(),
        )
        owner = owner_for_proceed(state)
        self.assertEqual(
            owner.dependencies,
            (member.cert,),
        )

        published = publication_step(
            scenario.initial_configuration,
            scenario.safe_candidate,
            scenario.safe_metadata,
            new_bodies=scenario.safe_new_bodies,
            new_registrations=scenario.safe_new_registrations,
        )
        self.assertTrue(published.decision.accepted)

        invoked = invoke_proceed(
            published.configuration,
            state,
        )
        self.assertTrue(invoked.decision.accepted)
        self.assertEqual(invoked.binding_id, "describe-dog-binding")
        self.assertIsNotNone(invoked.configuration)
        assert invoked.configuration is not None
        self.assertIsInstance(invoked.configuration.control, Captured)
        assert isinstance(invoked.configuration.control, Captured)
        self.assertEqual(
            invoked.configuration.control.lease.world.resolved.world_id,
            "W1",
        )

        entered = program_step(invoked.configuration)
        self.assertEqual(entered.kind, StepKind.STEPPED)
        self.assertEqual(entered.label, "invoke")
        self.assertIsInstance(entered.configuration.control, Evaluate)
        assert isinstance(entered.configuration.control, Evaluate)
        self.assertEqual(
            entered.configuration.control.owner_body_id,
            "describe-dog-body",
        )

        repeated = invoke_proceed(
            published.configuration,
            invoked.state,
        )
        self.assertEqual(
            repeated.decision.kind,
            DecisionKind.REJECT,
        )
        self.assertIn(
            ReasonCode.PROCEED_ALREADY_CONSUMED.value,
            repeated.decision.reasons,
        )

    def test_multishot_requires_explicit_policy(self):
        scenario = build_paper_scenario()
        proxy = make_proxy(scenario)
        member = proxy.members[0]
        state = capture_proceed(
            token_id="proceed-many",
            member=member,
            receiver=proxy.target,
            arguments=(),
            policy=ProceedPolicy.MULTI_SHOT,
        )
        first = invoke_proceed(
            scenario.initial_configuration,
            state,
        )
        self.assertTrue(first.decision.accepted)
        second = invoke_proceed(
            scenario.initial_configuration,
            first.state,
        )
        self.assertTrue(second.decision.accepted)
        self.assertEqual(second.state.invocation_count, 2)


if __name__ == "__main__":
    unittest.main()
