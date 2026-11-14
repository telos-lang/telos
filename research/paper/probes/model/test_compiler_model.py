"""Authored certificate-producing elaboration controls. Not executed here."""

import unittest

from .compiler import RawLet, RawReturn, RawSend, elaborate_body, registration_for_bodies
from .decisions import DecisionKind, ReasonCode
from .machine import Let, Literal, Local, Send, Value
from .scenarios import build_paper_scenario


class CompilerModelTests(unittest.TestCase):
    def test_send_elaboration_emits_complete_checked_certificate(self):
        scenario = build_paper_scenario()
        world = scenario.initial_configuration.root.current.semantic
        result = elaborate_body(
            world,
            code_id="single-send-code",
            body_id="single-send-body",
            body_digest="single-send-digest",
            receiver_bound="Animal",
            argument_bounds=(),
            result_bound="Text",
            raw_expr=RawSend("describe", None, Local(0), (), "Text"),
        )
        self.assertTrue(result.decision.accepted)
        self.assertIsNotNone(result.body)
        assert result.body is not None
        self.assertIsInstance(result.body.expr, Send)
        self.assertEqual(len(result.body.dependencies), 1)

        cert = result.body.dependencies[0]
        self.assertEqual(cert.receiver_bound, "Animal")
        self.assertEqual(cert.argument_bounds, ())
        self.assertEqual(cert.result_bound, "Text")
        self.assertEqual(
            tuple(call.receiver for call in cert.exact_domain),
            ("Animal", "Dog"),
        )
        self.assertEqual(cert.formation_errors(world.graph), ())

    def test_elaboration_rejects_result_contract_not_satisfied_by_world(self):
        scenario = build_paper_scenario()
        world = scenario.initial_configuration.root.current.semantic
        result = elaborate_body(
            world,
            code_id="bad-code",
            body_id="bad-body",
            body_digest="bad-digest",
            receiver_bound="Animal",
            argument_bounds=(),
            result_bound="Socket",
            raw_expr=RawSend("describe", None, Local(0), (), "Socket"),
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ELABORATION_CALL_REJECTED.value,
            result.decision.reasons,
        )
        self.assertIn(
            ReasonCode.RESULT_WIDENING.value,
            result.decision.reasons,
        )

    def test_let_elaboration_threads_generated_dependencies(self):
        scenario = build_paper_scenario()
        world = scenario.initial_configuration.root.current.semantic
        result = elaborate_body(
            world,
            code_id="two-send-code",
            body_id="two-send-body",
            body_digest="two-send-digest",
            receiver_bound="Animal",
            argument_bounds=(),
            result_bound="Text",
            raw_expr=RawLet(
                RawSend("describe", None, Local(0), (), "Text"),
                RawSend("describe", None, Local(0), (), "Text"),
            ),
        )
        self.assertTrue(result.decision.accepted)
        self.assertIsNotNone(result.body)
        assert result.body is not None
        self.assertIsInstance(result.body.expr, Let)
        self.assertEqual(len(result.body.dependencies), 2)
        self.assertNotEqual(
            result.body.dependencies[0].cert_id,
            result.body.dependencies[1].cert_id,
        )

    def test_body_result_must_be_below_declared_result(self):
        scenario = build_paper_scenario()
        world = scenario.initial_configuration.root.current.semantic
        result = elaborate_body(
            world,
            code_id="literal-code",
            body_id="literal-body",
            body_digest="literal-digest",
            receiver_bound="Animal",
            argument_bounds=(),
            result_bound="Text",
            raw_expr=RawReturn(Literal(Value("Socket", "wrong"))),
        )
        self.assertEqual(result.decision.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.ELABORATION_TYPE_ERROR.value,
            result.decision.reasons,
        )

    def test_registration_collects_body_dependencies(self):
        scenario = build_paper_scenario()
        registration = registration_for_bodies(
            scenario.old_caller.code_id,
            (scenario.old_caller,),
        )
        self.assertEqual(registration.body_ids, (scenario.old_caller.body_id,))
        self.assertEqual(
            registration.dependencies,
            scenario.old_caller.dependencies,
        )


if __name__ == "__main__":
    unittest.main()
