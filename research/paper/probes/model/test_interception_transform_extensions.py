"""Focused controls for transformed typed-interception extensions.

These tests stay entirely in the executable paper model.  They exercise the
ratified exposed-first semantics with a nonidentity argument map, independent
mapped-route admission, source-arm provenance, and fixed generic state.
"""

import unittest

from .core import (
    Arm,
    CallCert,
    DispatchKey,
    DispatchWorld,
    RouteEntry,
    RouteKey,
    SelectionKind,
    TypeGraph,
    select_minima,
)
from .interception import (
    ArmTransform,
    TypeMap,
    construct_transformation,
    derive_transformed_surface,
    exposed_arm_id,
    mapped_arm_shape_holds,
)


def build_nonidentity_argument_map_world(*, generic=None):
    graph = TypeGraph(
        types=(
            "Builder",
            "Node",
            "Expr",
            "Result",
            "ExprId",
            "LazyNode",
            "LazyExpr",
            "WrappedResult",
            "WrappedExprId",
        ),
        parents=(
            ("Expr", ("Node",)),
            ("ExprId", ("Result",)),
            ("LazyExpr", ("LazyNode",)),
            ("WrappedExprId", ("WrappedResult",)),
        ),
        runtime_types=(
            "Builder",
            "Node",
            "Expr",
            "ExprId",
            "LazyNode",
            "LazyExpr",
            "WrappedResult",
            "WrappedExprId",
        ),
    )
    entry = RouteEntry(
        RouteKey("Builder", "consume"),
        (
            Arm(
                "consume-node",
                ("Node",),
                "Result",
                "consume-node-binding",
                "consume-node-body",
            ),
            Arm(
                "consume-expr",
                ("Expr",),
                "ExprId",
                "consume-expr-binding",
                "consume-expr-body",
            ),
        ),
    )
    world = DispatchWorld(
        graph=graph,
        entries=(entry,),
        generic_descriptors=(None, generic) if generic is not None else (None,),
    )
    argument_map = TypeMap((("Node", "LazyNode"), ("Expr", "LazyExpr")))
    result_map = TypeMap(
        (("Result", "WrappedResult"), ("ExprId", "WrappedExprId"))
    )
    transform = ArmTransform(result_map=result_map, argument_map=argument_map)
    return graph, world, entry, transform


class TransformedExtensionModelTests(unittest.TestCase):
    def test_nonidentity_argument_map_selects_exposed_before_source(self):
        _, world, _, transform = build_nonidentity_argument_map_world()
        derived = derive_transformed_surface(world, transform)
        self.assertTrue(derived.ok, derived.reasons)
        assert derived.surface is not None

        cert = CallCert(
            "Builder",
            "consume",
            ("LazyNode",),
            "WrappedResult",
        )
        exact = DispatchKey("Builder", "consume", ("LazyExpr",))

        # The mapped caller value is deliberately not a source-domain value.
        # A source-preselection implementation would miss here.
        source_selection = select_minima(world, exact)
        self.assertIs(source_selection.kind, SelectionKind.MISS)

        built = construct_transformation(derived.surface, cert, exact)
        self.assertTrue(built.ok, built.reasons)
        assert built.evidence is not None
        self.assertEqual(
            built.evidence.exposed.arm_id,
            exposed_arm_id("consume-expr"),
        )
        self.assertEqual(built.evidence.exposed.arguments, ("LazyExpr",))
        self.assertEqual(built.evidence.exposed.result, "WrappedExprId")
        self.assertEqual(built.evidence.source.arm_id, "consume-expr")
        self.assertEqual(built.evidence.source.arguments, ("Expr",))
        self.assertEqual(built.evidence.source.result, "ExprId")
        self.assertTrue(
            mapped_arm_shape_holds(
                transform,
                built.evidence.source,
                built.evidence.exposed,
            )
        )

    def test_argument_map_domain_collapse_is_rejected_by_route_admission(self):
        _, world, _, transform = build_nonidentity_argument_map_world()
        collapsed = ArmTransform(
            result_map=transform.result_map,
            argument_map=TypeMap(
                (("Node", "LazyNode"), ("Expr", "LazyNode"))
            ),
        )
        derived = derive_transformed_surface(world, collapsed)
        self.assertFalse(derived.ok)
        self.assertIn("XFORM_EXPOSED_ROUTE_SET_NOT_ADMITTED", derived.reasons)

    def test_structurally_equal_exposed_arms_keep_distinct_source_provenance(self):
        graph = TypeGraph(
            types=("Builder", "Node", "Result", "WrappedResult"),
            parents=(),
            runtime_types=("Builder", "Node", "Result", "WrappedResult"),
        )
        transform = ArmTransform.result_only(
            TypeMap((("Result", "WrappedResult"),))
        )

        def one_arm_world(arm_id):
            return DispatchWorld(
                graph=graph,
                entries=(
                    RouteEntry(
                        RouteKey("Builder", "read"),
                        (
                            Arm(
                                arm_id,
                                ("Node",),
                                "Result",
                                f"{arm_id}-binding",
                                f"{arm_id}-body",
                            ),
                        ),
                    ),
                ),
            )

        left = derive_transformed_surface(one_arm_world("left-source"), transform)
        right = derive_transformed_surface(one_arm_world("right-source"), transform)
        self.assertTrue(left.ok, left.reasons)
        self.assertTrue(right.ok, right.reasons)
        assert left.surface is not None and right.surface is not None

        left_entry = left.surface.exposed_world.entry("Builder", "read")
        right_entry = right.surface.exposed_world.entry("Builder", "read")
        assert left_entry is not None and right_entry is not None
        self.assertEqual(
            (left_entry.arms[0].parameters, left_entry.arms[0].result),
            (right_entry.arms[0].parameters, right_entry.arms[0].result),
        )

        route = RouteKey("Builder", "read")
        left_source = left.surface.source_of(route, exposed_arm_id("left-source"))
        right_source = right.surface.source_of(route, exposed_arm_id("right-source"))
        assert left_source is not None and right_source is not None
        self.assertEqual(left_source.arm_id, "left-source")
        self.assertEqual(right_source.arm_id, "right-source")
        self.assertNotEqual(left_source.arm_id, right_source.arm_id)

    def test_fixed_generic_is_shared_by_site_exposed_and_source(self):
        generic = "G:Expr"
        _, world, _, transform = build_nonidentity_argument_map_world(
            generic=generic
        )
        derived = derive_transformed_surface(world, transform)
        self.assertTrue(derived.ok, derived.reasons)
        assert derived.surface is not None

        cert = CallCert(
            "Builder",
            "consume",
            ("LazyNode",),
            "WrappedResult",
            generic_descriptor=generic,
        )
        exact = DispatchKey(
            "Builder",
            "consume",
            ("LazyExpr",),
            generic=generic,
        )
        built = construct_transformation(derived.surface, cert, exact)
        self.assertTrue(built.ok, built.reasons)
        assert built.evidence is not None
        self.assertEqual(built.evidence.site.generic, generic)
        self.assertEqual(built.evidence.exposed.generic, generic)
        self.assertEqual(built.evidence.source.generic, generic)


if __name__ == "__main__":
    unittest.main()
