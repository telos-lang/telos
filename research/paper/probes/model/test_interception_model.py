"""Authored controls for the P3 finite interception model.

Intentionally not executed as part of the repository reorganization.
"""

import unittest

from .core import (
    Arm,
    CallCert,
    DispatchKey,
    DispatchWorld,
    RouteEntry,
    RouteKey,
    TypeGraph,
)
from .interception import (
    ArmKey,
    FiniteResultTransform,
    InvocationEvidence,
    ResultRekey,
    SiteKey,
    arm_indexed_safety,
    construct_invocation,
    rekey_result_within_transformed_site,
    rekey_selected_arm,
    same_surface_stack_aligned,
    site_from_arm,
    site_only_safety,
)


def build_interception_world():
    graph = TypeGraph(
        types=(
            "Builder",
            "Node",
            "Expr",
            "Result",
            "ExprId",
            "WrappedResult",
            "WrappedExprId",
        ),
        parents=(
            ("Expr", ("Node",)),
            ("ExprId", ("Result",)),
            ("WrappedExprId", ("WrappedResult",)),
        ),
        runtime_types=(
            "Builder",
            "Node",
            "Expr",
            "Result",
            "ExprId",
            "WrappedResult",
            "WrappedExprId",
        ),
    )
    entry = RouteEntry(
        RouteKey("Builder", "add"),
        (
            Arm(
                arm_id="add-node",
                parameters=("Node",),
                result="Result",
                binding_id="add-node-binding",
                body_digest="add-node-body",
            ),
            Arm(
                arm_id="add-expr",
                parameters=("Expr",),
                result="ExprId",
                binding_id="add-expr-binding",
                body_digest="add-expr-body",
            ),
        ),
    )
    world = DispatchWorld(graph=graph, entries=(entry,))
    cert = CallCert(
        receiver_bound="Builder",
        selector="add",
        argument_bounds=("Node",),
        result_bound="Result",
    )
    exact = DispatchKey(
        receiver="Builder",
        selector="add",
        arguments=("Expr",),
    )
    return graph, world, cert, exact, entry


class TypedInterceptionModelTests(unittest.TestCase):
    def test_machine_construction_distinguishes_site_from_selected_arm(self):
        graph, world, cert, exact, _ = build_interception_world()
        built = construct_invocation(world, cert, exact)

        self.assertTrue(built.ok)
        self.assertIsNotNone(built.evidence)
        assert built.evidence is not None
        self.assertEqual(built.evidence.site.arguments, ("Node",))
        self.assertEqual(built.evidence.site.result, "Result")
        self.assertEqual(built.evidence.arm.arguments, ("Expr",))
        self.assertEqual(built.evidence.arm.result, "ExprId")
        self.assertTrue(
            graph.is_subtype(
                built.evidence.arm.result,
                built.evidence.site.result,
            )
        )

    def test_arm_rekey_uses_selected_arm_not_site_result(self):
        graph, world, cert, exact, entry = build_interception_world()
        built = construct_invocation(world, cert, exact)
        assert built.evidence is not None

        mapping = ResultRekey(
            (
                ("Result", "WrappedResult"),
                ("ExprId", "WrappedExprId"),
            )
        )
        self.assertTrue(mapping.route_monotone(graph, entry))

        rekeyed = rekey_selected_arm(built.evidence, mapping)
        self.assertEqual(rekeyed.result, "WrappedExprId")
        self.assertNotEqual(rekeyed.result, mapping.apply(cert.result_bound))
        self.assertTrue(
            rekey_result_within_transformed_site(
                graph,
                world,
                cert,
                built.evidence,
                mapping,
            )
        )

    def test_site_only_transform_has_non_join_preserving_witness(self):
        expr = frozenset(("expr-id",))
        stmt = frozenset(("stmt-id",))
        both = expr | stmt

        transform = FiniteResultTransform(
            "box-like",
            (
                (expr, frozenset(("box-expr",))),
                (stmt, frozenset(("box-stmt",))),
                (
                    both,
                    frozenset(
                        ("box-expr", "box-stmt", "box-mixed")
                    ),
                ),
            ),
        )
        self.assertTrue(transform.monotone_on((expr, stmt, both)))

        safety = site_only_safety((expr, stmt), transform)
        self.assertFalse(safety.safe)
        self.assertEqual(
            safety.witness_atoms,
            frozenset(("box-mixed",)),
        )
        self.assertTrue(
            arm_indexed_safety((expr, stmt), transform)
        )

    def test_join_preserving_transform_is_site_only_boundary_control(self):
        expr = frozenset(("expr-id",))
        stmt = frozenset(("stmt-id",))
        both = expr | stmt
        transform = FiniteResultTransform(
            "tag-preserving",
            (
                (expr, frozenset(("tag-expr",))),
                (stmt, frozenset(("tag-stmt",))),
                (both, frozenset(("tag-expr", "tag-stmt"))),
            ),
        )

        safety = site_only_safety((expr, stmt), transform)
        self.assertTrue(safety.safe)
        self.assertFalse(safety.witness_atoms)

    def test_same_surface_stack_uses_outer_arm_as_inner_site(self):
        outer = InvocationEvidence(
            site=SiteKey(
                selector="add",
                generic=None,
                arguments=("Node",),
                result="Result",
            ),
            arm=ArmKey(
                arm_id="add-expr",
                selector="add",
                generic=None,
                arguments=("Expr",),
                result="ExprId",
            ),
            exact_call=DispatchKey(
                "Builder",
                "add",
                ("Expr",),
            ),
        )
        inner = InvocationEvidence(
            site=site_from_arm(outer.arm),
            arm=outer.arm,
            exact_call=outer.exact_call,
        )
        self.assertTrue(
            same_surface_stack_aligned(outer, inner)
        )

        wrong_inner = InvocationEvidence(
            site=outer.site,
            arm=outer.arm,
            exact_call=outer.exact_call,
        )
        self.assertFalse(
            same_surface_stack_aligned(outer, wrong_inner)
        )


if __name__ == "__main__":
    unittest.main()
