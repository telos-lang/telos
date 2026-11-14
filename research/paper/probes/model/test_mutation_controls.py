"""Authored mutation-kill controls. Intentionally not executed here."""

import unittest

from .checker import check_semantic_call
from .core import Arm, DispatchWorld, RouteEntry, RouteKey, SelectionKind
from .decisions import DecisionKind
from .fixtures import demo_graph
from .mutants import (
    check_call_trusting_supplied_domain,
    check_call_without_result_covariance,
    select_source_order,
)
from .mutations import drop_exact_domain_member
from .scenarios import build_paper_scenario
from .semantic import ExactCall, select_exact_call


class MutationControlTests(unittest.TestCase):
    def test_source_order_mutant_hides_incomparable_ambiguity(self):
        graph = demo_graph()
        world = DispatchWorld(
            graph=graph,
            entries=(
                RouteEntry(
                    RouteKey("Meet", "mix"),
                    (
                        Arm("left", ("Left",), "Text", "left-binding", "left-body"),
                        Arm("right", ("Right",), "Text", "right-binding", "right-body"),
                    ),
                ),
            ),
            generic_descriptors=(None,),
            world_id="ambiguous",
        )
        call = ExactCall("Meet", "mix", ("Meet",), None)

        reference = select_exact_call(world, call)
        mutant = select_source_order(world, call)
        self.assertEqual(reference.kind, SelectionKind.AMBIGUOUS)
        self.assertEqual(mutant.kind, SelectionKind.SELECTED)

    def test_result_covariance_mutant_accepts_widening_candidate(self):
        scenario = build_paper_scenario()
        cert = scenario.old_caller.dependencies[0]

        reference = check_semantic_call(
            scenario.widening_candidate,
            cert,
        )
        mutant = check_call_without_result_covariance(
            scenario.widening_candidate,
            cert,
        )
        self.assertEqual(reference.kind, DecisionKind.REJECT)
        self.assertTrue(mutant.accepted)

    def test_trusted_domain_mutant_misses_omitted_bad_tuple(self):
        scenario = build_paper_scenario()
        cert = scenario.old_caller.dependencies[0]
        dog_index = next(
            index
            for index, call in enumerate(cert.exact_domain)
            if call.receiver == "Dog"
        )
        truncated = drop_exact_domain_member(cert, index=dog_index)

        reference = check_semantic_call(
            scenario.widening_candidate,
            truncated,
        )
        mutant = check_call_trusting_supplied_domain(
            scenario.widening_candidate,
            truncated,
        )
        self.assertEqual(reference.kind, DecisionKind.REJECT)
        self.assertTrue(mutant.accepted)


if __name__ == "__main__":
    unittest.main()
