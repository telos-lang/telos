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
    FinalityIndex,
    FiniteResultTransform,
    InvocationEvidence,
    ResultRekey,
    RestClauseStub,
    SiteKey,
    arm_indexed_safety,
    build_result_mapped_route,
    compose_result_rekeys,
    construct_interception_entry,
    construct_invocation,
    construct_rest_invocation,
    mapped_route_preserves_final_arms,
    proceed_reselect,
    proceed_result_refines_site,
    rekey_composition_holds,
    rekey_in_mapped_route,
    rekey_result_within_transformed_site,
    rekey_selected_arm,
    rest_invocation_uses_exact_selector,
    same_surface_stack_aligned,
    same_surface_stack_chain,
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


    def test_mapped_route_has_unique_arm_correspondence(self):
        graph, world, cert, exact, entry = build_interception_world()
        built = construct_invocation(world, cert, exact)
        assert built.evidence is not None

        mapping = ResultRekey(
            (
                ("Result", "WrappedResult"),
                ("ExprId", "WrappedExprId"),
            )
        )
        mapped = build_result_mapped_route(graph, entry, mapping)
        self.assertTrue(mapped.ok)
        self.assertIsNotNone(mapped.route)
        assert mapped.route is not None

        rekeyed = rekey_in_mapped_route(
            built.evidence,
            mapped.route,
        )
        self.assertTrue(rekeyed.ok)
        self.assertIsNotNone(rekeyed.target)
        assert rekeyed.target is not None
        self.assertEqual(
            rekeyed.target.source_arm_id,
            "add-expr",
        )
        self.assertEqual(
            rekeyed.target.arguments,
            ("Expr",),
        )
        self.assertEqual(
            rekeyed.target.result,
            "WrappedExprId",
        )

    def test_nonmonotone_result_mapping_is_not_a_negative_theorem_witness(self):
        graph, _, _, _, entry = build_interception_world()
        bad = ResultRekey(
            (
                ("Result", "WrappedExprId"),
                ("ExprId", "WrappedResult"),
            )
        )
        mapped = build_result_mapped_route(graph, entry, bad)
        self.assertFalse(mapped.ok)
        self.assertIn(
            "MAPPED_ROUTE_NOT_MONOTONE_OR_WELL_FORMED",
            mapped.reasons,
        )

    def test_rekey_composition_is_arm_indexed(self):
        _, world, cert, exact, _ = build_interception_world()
        built = construct_invocation(world, cert, exact)
        assert built.evidence is not None

        first = ResultRekey(
            (
                ("Result", "WrappedResult"),
                ("ExprId", "WrappedExprId"),
            )
        )
        second = ResultRekey(
            (
                ("WrappedResult", "Result"),
                ("WrappedExprId", "ExprId"),
            )
        )
        composed = compose_result_rekeys(
            first,
            second,
            ("Result", "ExprId"),
        )
        self.assertEqual(
            composed.apply("ExprId"),
            "ExprId",
        )
        self.assertTrue(
            rekey_composition_holds(
                built.evidence,
                first,
                second,
            )
        )

    def test_proceed_reselects_more_specific_target_arm(self):
        graph, target_world, cert, exact, entry = build_interception_world()
        broad_entry = RouteEntry(
            entry.key,
            (entry.arms[0],),
        )
        proxy_world = DispatchWorld(
            graph=graph,
            entries=(broad_entry,),
        )
        built = construct_invocation(
            proxy_world,
            cert,
            exact,
        )
        self.assertTrue(built.ok)
        assert built.evidence is not None
        self.assertEqual(
            built.evidence.arm.arm_id,
            "add-node",
        )

        proceeded = proceed_reselect(
            target_world,
            built.evidence,
            target_receiver="Builder",
        )
        self.assertTrue(proceeded.ok)
        self.assertIsNotNone(proceeded.target_arm)
        assert proceeded.target_arm is not None
        self.assertEqual(
            proceeded.target_arm.arm_id,
            "add-expr",
        )
        self.assertEqual(
            proceeded.target_arm.result,
            "ExprId",
        )
        self.assertTrue(
            proceed_result_refines_site(
                graph,
                built.evidence,
                proceeded,
            )
        )

    def test_proceed_with_arguments_is_bounded_by_retained_arm(self):
        graph, target_world, cert, exact, entry = build_interception_world()
        proxy_world = DispatchWorld(
            graph=graph,
            entries=(RouteEntry(entry.key, (entry.arms[1],)),),
        )
        narrow_cert = CallCert(
            receiver_bound="Builder",
            selector="add",
            argument_bounds=("Expr",),
            result_bound="ExprId",
        )
        built = construct_invocation(
            proxy_world,
            narrow_cert,
            exact,
        )
        assert built.evidence is not None

        rejected = proceed_reselect(
            target_world,
            built.evidence,
            target_receiver="Builder",
            arguments=("Node",),
        )
        self.assertFalse(rejected.ok)
        self.assertIn(
            "PROCEED_ARGUMENT_OUTSIDE_ARM",
            rejected.reasons,
        )

    def test_stack_chain_uses_each_outer_arm_as_next_site(self):
        graph, world, cert, exact, _ = build_interception_world()
        outer = construct_invocation(
            world,
            cert,
            exact,
        )
        assert outer.evidence is not None

        inner_cert = CallCert(
            receiver_bound="Builder",
            selector="add",
            argument_bounds=outer.evidence.arm.arguments,
            result_bound=outer.evidence.arm.result,
        )
        inner = construct_invocation(
            world,
            inner_cert,
            exact,
        )
        assert inner.evidence is not None

        self.assertEqual(
            inner.evidence.site,
            site_from_arm(outer.evidence.arm),
        )
        self.assertTrue(
            same_surface_stack_chain(
                graph,
                (outer.evidence, inner.evidence),
            )
        )

        self.assertFalse(
            same_surface_stack_chain(
                graph,
                (
                    outer.evidence,
                    InvocationEvidence(
                        site=outer.evidence.site,
                        arm=inner.evidence.arm,
                        exact_call=inner.evidence.exact_call,
                    ),
                ),
            )
        )

    def test_target_final_arm_bypasses_handler(self):
        graph, world, cert, exact, entry = build_interception_world()
        finality = FinalityIndex(
            ((entry.key, "add-expr"),)
        )
        entered = construct_interception_entry(
            world,
            cert,
            exact,
            finality,
        )
        self.assertTrue(entered.ok)
        self.assertFalse(entered.intercepted)
        self.assertIn(
            "TARGET_FINAL_BYPASS",
            entered.reasons,
        )

        mapping = ResultRekey(
            (
                ("Result", "WrappedResult"),
                ("ExprId", "WrappedExprId"),
            )
        )
        mapped = build_result_mapped_route(
            graph,
            entry,
            mapping,
        )
        assert mapped.route is not None
        self.assertFalse(
            mapped_route_preserves_final_arms(
                entry,
                mapped.route,
                finality,
            )
        )

    def test_identity_mapping_preserves_final_arm_semantics(self):
        graph, _, _, _, entry = build_interception_world()
        finality = FinalityIndex(
            ((entry.key, "add-expr"),)
        )
        identity = ResultRekey(
            (
                ("Result", "Result"),
                ("ExprId", "ExprId"),
            )
        )
        mapped = build_result_mapped_route(
            graph,
            entry,
            identity,
        )
        assert mapped.route is not None
        self.assertTrue(
            mapped_route_preserves_final_arms(
                entry,
                mapped.route,
                finality,
            )
        )

    def test_one_rest_stub_preserves_each_exact_incoming_selector(self):
        graph, _, _, _, entry = build_interception_world()
        foo_entry = RouteEntry(
            RouteKey("Builder", "getFoo"),
            entry.arms,
        )
        bar_entry = RouteEntry(
            RouteKey("Builder", "getBar"),
            entry.arms,
        )
        world = DispatchWorld(
            graph=graph,
            entries=(foo_entry, bar_entry),
        )
        stub = RestClauseStub(
            clause_id="rest-get",
            receiver_bound="Builder",
            argument_bounds=("Node",),
            result_bound="Result",
        )
        self.assertEqual(stub.generated_stub_count, 1)

        for selector in ("getFoo", "getBar"):
            exact = DispatchKey(
                "Builder",
                selector,
                ("Expr",),
            )
            built = construct_rest_invocation(
                world,
                stub,
                exact,
            )
            self.assertTrue(built.ok)
            assert built.evidence is not None
            self.assertTrue(
                rest_invocation_uses_exact_selector(
                    built.evidence,
                    selector,
                )
            )

    def test_ground_generic_descriptor_is_shared_by_site_arm_and_proceed(self):
        graph, _, cert, exact, entry = build_interception_world()
        generic = "G:Expr"
        world = DispatchWorld(
            graph=graph,
            entries=(entry,),
            generic_descriptors=(None, generic),
        )
        generic_cert = CallCert(
            receiver_bound=cert.receiver_bound,
            selector=cert.selector,
            argument_bounds=cert.argument_bounds,
            result_bound=cert.result_bound,
            generic_descriptor=generic,
        )
        generic_exact = DispatchKey(
            receiver=exact.receiver,
            selector=exact.selector,
            arguments=exact.arguments,
            generic=generic,
        )
        built = construct_invocation(
            world,
            generic_cert,
            generic_exact,
        )
        self.assertTrue(built.ok)
        assert built.evidence is not None
        self.assertEqual(
            built.evidence.site.generic,
            generic,
        )
        self.assertEqual(
            built.evidence.arm.generic,
            generic,
        )

        proceeded = proceed_reselect(
            world,
            built.evidence,
            target_receiver="Builder",
        )
        self.assertTrue(proceeded.ok)
        assert proceeded.target_call is not None
        assert proceeded.target_arm is not None
        self.assertEqual(
            proceeded.target_call.generic,
            generic,
        )
        self.assertEqual(
            proceeded.target_arm.generic,
            generic,
        )


if __name__ == "__main__":
    unittest.main()
