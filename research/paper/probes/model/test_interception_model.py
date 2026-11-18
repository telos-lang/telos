"""Controls for the P3 finite interception model (ratified dispatch suite).

Rekey and final-route bypass are gone: transforming proxies select in their
admitted exposed route set and take the source arm from MappedArmOf
provenance; finality is metadata with no mediation semantics.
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
    ArmTransform,
    FinalityIndex,
    FiniteResultTransform,
    InvocationEvidence,
    RestClauseStub,
    SiteKey,
    SiteMode,
    TypeMap,
    arm_indexed_safety,
    compose_type_maps,
    construct_invocation,
    construct_rest_invocation,
    construct_transformation,
    derive_transformed_surface,
    exposed_arm_id,
    mapped_arm_shape_holds,
    proceed_reselect,
    proceed_result_refines_site,
    rest_invocation_uses_exact_selector,
    result_only_selection_is_image_of_source_selection,
    same_surface_stack_aligned,
    same_surface_stack_chain,
    site_from_arm,
    site_only_safety,
)


WRAP = TypeMap(
    (
        ("Result", "WrappedResult"),
        ("ExprId", "WrappedExprId"),
    )
)


def exposed_cert():
    return CallCert(
        receiver_bound="Builder",
        selector="add",
        argument_bounds=("Node",),
        result_bound="WrappedResult",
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

    def test_exposed_arm_is_selected_not_derived_from_site_result(self):
        graph, world, cert, exact, entry = build_interception_world()
        derived = derive_transformed_surface(
            world,
            ArmTransform.result_only(WRAP),
        )
        self.assertTrue(derived.ok, derived.reasons)
        assert derived.surface is not None

        built = construct_transformation(
            derived.surface,
            exposed_cert(),
            exact,
        )
        self.assertTrue(built.ok, built.reasons)
        assert built.evidence is not None
        self.assertEqual(built.evidence.exposed.result, "WrappedExprId")
        self.assertEqual(
            built.evidence.exposed.arm_id,
            exposed_arm_id("add-expr"),
        )
        self.assertEqual(built.evidence.source.arm_id, "add-expr")
        self.assertEqual(built.evidence.source.result, "ExprId")
        # The handler bound is the selected exposed arm, never FR(Site).
        self.assertNotEqual(
            built.evidence.exposed.result,
            WRAP.apply(cert.result_bound),
        )
        self.assertTrue(
            mapped_arm_shape_holds(
                ArmTransform.result_only(WRAP),
                built.evidence.source,
                built.evidence.exposed,
            )
        )
        self.assertTrue(
            graph.is_subtype(
                built.evidence.exposed.result,
                built.evidence.site.result,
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


    def test_every_exposed_arm_has_retained_source_provenance(self):
        graph, world, cert, exact, entry = build_interception_world()
        derived = derive_transformed_surface(
            world,
            ArmTransform.result_only(WRAP),
        )
        assert derived.surface is not None
        surface = derived.surface

        self.assertEqual(len(surface.provenance), len(entry.arms))
        for source in entry.arms:
            self.assertEqual(
                surface.source_of(entry.key, exposed_arm_id(source.arm_id)),
                source,
            )
        # Provenance is keyed by the generated arm identity, not recovered by
        # structural search: a source arm id is not an exposed arm id.
        self.assertIsNone(surface.source_of(entry.key, "add-expr"))

        for arguments in (("Node",), ("Expr",)):
            call = DispatchKey("Builder", "add", arguments)
            self.assertTrue(
                result_only_selection_is_image_of_source_selection(
                    surface,
                    call,
                )
            )

    def test_nonmonotone_result_mapping_is_not_an_admitted_surface(self):
        graph, world, _, _, entry = build_interception_world()
        bad = TypeMap(
            (
                ("Result", "WrappedExprId"),
                ("ExprId", "WrappedResult"),
            )
        )
        derived = derive_transformed_surface(
            world,
            ArmTransform.result_only(bad),
        )
        self.assertFalse(derived.ok)
        self.assertIn(
            "XFORM_EXPOSED_ROUTE_SET_NOT_ADMITTED",
            derived.reasons,
        )

        partial = TypeMap((("ExprId", "WrappedExprId"),))
        missing = derive_transformed_surface(
            world,
            ArmTransform.result_only(partial),
        )
        self.assertFalse(missing.ok)
        self.assertIn("XFORM_MAP_ROW_MISSING:add-node", missing.reasons)

    def test_type_map_composition_is_applied_to_source_results(self):
        _, world, _, exact, _ = build_interception_world()
        first = WRAP
        second = TypeMap(
            (
                ("WrappedResult", "Result"),
                ("WrappedExprId", "ExprId"),
            )
        )
        composed = compose_type_maps(
            first,
            second,
            ("Result", "ExprId"),
        )
        self.assertEqual(composed.apply("ExprId"), "ExprId")
        self.assertTrue(composed.is_identity)

        derived = derive_transformed_surface(
            world,
            ArmTransform.result_only(composed),
        )
        assert derived.surface is not None
        built = construct_transformation(
            derived.surface,
            CallCert("Builder", "add", ("Node",), "Result"),
            exact,
        )
        assert built.evidence is not None
        self.assertEqual(
            built.evidence.exposed.result,
            second.apply(first.apply(built.evidence.source.result)),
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

    def test_finality_metadata_does_not_change_invocation_construction(self):
        graph, world, cert, exact, entry = build_interception_world()
        finality = FinalityIndex(
            ((entry.key, "add-expr"),)
        )
        self.assertTrue(finality.is_final(entry.key, "add-expr"))

        # FINAL-INHERITANCE-ONLY: no construction relation takes finality.
        # The selected final arm yields ordinary interception evidence.
        built = construct_invocation(world, cert, exact)
        self.assertTrue(built.ok)
        assert built.evidence is not None
        self.assertEqual(built.evidence.arm.arm_id, "add-expr")
        self.assertIs(built.evidence.mode, SiteMode.PROVEN)

        # No transforming-proxy rule keeps final routes unmapped: the final
        # arm is mapped like every other arm (proxies.md section 3).
        derived = derive_transformed_surface(
            world,
            ArmTransform.result_only(WRAP),
        )
        self.assertTrue(derived.ok, derived.reasons)
        assert derived.surface is not None
        final_exposed = derived.surface.exposed_world.entry(
            "Builder",
            "add",
        )
        assert final_exposed is not None
        mapped = {arm.arm_id: arm for arm in final_exposed.arms}
        self.assertEqual(
            mapped[exposed_arm_id("add-expr")].result,
            "WrappedExprId",
        )

    def test_identity_result_map_yields_same_shaped_exposed_arms(self):
        graph, world, _, _, entry = build_interception_world()
        identity = TypeMap(
            (
                ("Result", "Result"),
                ("ExprId", "ExprId"),
            )
        )
        derived = derive_transformed_surface(
            world,
            ArmTransform.result_only(identity),
        )
        assert derived.surface is not None
        exposed = derived.surface.exposed_world.entry("Builder", "add")
        assert exposed is not None
        self.assertEqual(
            tuple((arm.parameters, arm.result) for arm in exposed.arms),
            tuple((arm.parameters, arm.result) for arm in entry.arms),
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

    def test_checked_site_construction_invents_no_result_fact(self):
        graph, world, _, _, _ = build_interception_world()
        claimed = CallCert(
            receiver_bound="Builder",
            selector="add",
            argument_bounds=("Node",),
            result_bound="ExprId",
        )
        node_call = DispatchKey("Builder", "add", ("Node",))

        proven = construct_invocation(world, claimed, node_call)
        self.assertFalse(proven.ok)
        self.assertIn("RESULT_WIDENING", proven.reasons)

        checked = construct_invocation(
            world,
            claimed,
            node_call,
            SiteMode.CHECKED,
        )
        self.assertTrue(checked.ok, checked.reasons)
        assert checked.evidence is not None
        self.assertIs(checked.evidence.mode, SiteMode.CHECKED)
        self.assertEqual(checked.evidence.arm.result, "Result")
        self.assertFalse(
            graph.is_subtype(
                checked.evidence.arm.result,
                checked.evidence.site.result,
            )
        )


if __name__ == "__main__":
    unittest.main()
