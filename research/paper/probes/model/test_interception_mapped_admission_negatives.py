"""Negative formation controls for transformed typed-interception surfaces.

Each test kills one way an implementation could incorrectly treat a mapped
surface as automatically valid merely because the source surface is admitted.
"""

import unittest

from .core import (
    Arm,
    DispatchKey,
    DispatchWorld,
    Guard,
    RouteEntry,
    RouteKey,
    Tri,
    TypeGraph,
)
from .interception import ArmTransform, TypeMap, derive_transformed_surface
from .test_interception_transform_extensions import (
    build_nonidentity_argument_map_world,
)


class MappedRouteAdmissionNegativeTests(unittest.TestCase):
    def test_missing_argument_map_row_rejects_surface(self):
        _, world, _, transform = build_nonidentity_argument_map_world()
        incomplete = ArmTransform(
            result_map=transform.result_map,
            argument_map=TypeMap((("Node", "LazyNode"),)),
        )

        derived = derive_transformed_surface(world, incomplete)

        self.assertFalse(derived.ok)
        self.assertIn("XFORM_MAP_ROW_MISSING:consume-expr", derived.reasons)

    def test_missing_result_map_row_rejects_surface(self):
        _, world, _, transform = build_nonidentity_argument_map_world()
        incomplete = ArmTransform(
            result_map=TypeMap((("Result", "WrappedResult"),)),
            argument_map=transform.argument_map,
        )

        derived = derive_transformed_surface(world, incomplete)

        self.assertFalse(derived.ok)
        self.assertIn("XFORM_MAP_ROW_MISSING:consume-expr", derived.reasons)

    def test_unknown_mapped_argument_type_rejects_surface(self):
        _, world, _, transform = build_nonidentity_argument_map_world()
        bad = ArmTransform(
            result_map=transform.result_map,
            argument_map=TypeMap(
                (("Node", "LazyNode"), ("Expr", "NotInGraph"))
            ),
        )

        derived = derive_transformed_surface(world, bad)

        self.assertFalse(derived.ok)
        self.assertIn(
            "XFORM_MAPPED_TYPE_UNKNOWN:consume-expr",
            derived.reasons,
        )

    def test_unknown_mapped_result_type_rejects_surface(self):
        _, world, _, transform = build_nonidentity_argument_map_world()
        bad = ArmTransform(
            result_map=TypeMap(
                (
                    ("Result", "WrappedResult"),
                    ("ExprId", "NotInGraph"),
                )
            ),
            argument_map=transform.argument_map,
        )

        derived = derive_transformed_surface(world, bad)

        self.assertFalse(derived.ok)
        self.assertIn(
            "XFORM_MAPPED_TYPE_UNKNOWN:consume-expr",
            derived.reasons,
        )

    def test_result_map_that_breaks_route_monotonicity_is_rejected(self):
        graph = TypeGraph(
            types=(
                "Builder",
                "Node",
                "Expr",
                "Result",
                "ExprId",
                "MappedBroad",
                "MappedNarrow",
            ),
            parents=(
                ("Expr", ("Node",)),
                ("ExprId", ("Result",)),
                ("MappedNarrow", ("MappedBroad",)),
            ),
            runtime_types=(
                "Builder",
                "Node",
                "Expr",
                "Result",
                "ExprId",
                "MappedBroad",
                "MappedNarrow",
            ),
        )
        world = DispatchWorld(
            graph=graph,
            entries=(
                RouteEntry(
                    RouteKey("Builder", "consume"),
                    (
                        Arm(
                            "consume-node",
                            ("Node",),
                            "Result",
                            "node-binding",
                            "node-body",
                        ),
                        Arm(
                            "consume-expr",
                            ("Expr",),
                            "ExprId",
                            "expr-binding",
                            "expr-body",
                        ),
                    ),
                ),
            ),
        )
        self.assertTrue(world.well_formed())

        # Source covariance is ExprId <: Result. The mapping reverses that
        # relationship: MappedBroad !<: MappedNarrow.
        transform = ArmTransform.result_only(
            TypeMap(
                (
                    ("Result", "MappedNarrow"),
                    ("ExprId", "MappedBroad"),
                )
            )
        )

        derived = derive_transformed_surface(world, transform)

        self.assertFalse(derived.ok)
        self.assertEqual(
            derived.reasons,
            ("XFORM_EXPOSED_ROUTE_SET_NOT_ADMITTED",),
        )

    def test_guarded_route_with_nonidentity_argument_map_is_rejected(self):
        graph = TypeGraph(
            types=("Builder", "Node", "Expr", "LazyNode", "LazyExpr", "Result"),
            parents=(
                ("Expr", ("Node",)),
                ("LazyExpr", ("LazyNode",)),
            ),
            runtime_types=("Builder", "Node", "Expr", "LazyNode", "LazyExpr", "Result"),
        )
        guard = Guard(
            (
                (
                    DispatchKey("Builder", "read", ("Node",)),
                    Tri.TRUE,
                ),
                (
                    DispatchKey("Builder", "read", ("Expr",)),
                    Tri.TRUE,
                ),
            )
        )
        world = DispatchWorld(
            graph=graph,
            entries=(
                RouteEntry(
                    RouteKey("Builder", "read"),
                    (
                        Arm(
                            "read-node",
                            ("Node",),
                            "Result",
                            "read-binding",
                            "read-body",
                            guard=guard,
                        ),
                    ),
                ),
            ),
        )
        self.assertTrue(world.well_formed())

        transform = ArmTransform(
            result_map=TypeMap((("Result", "Result"),)),
            argument_map=TypeMap(
                (("Node", "LazyNode"), ("Expr", "LazyExpr"))
            ),
        )

        derived = derive_transformed_surface(world, transform)

        self.assertFalse(derived.ok)
        self.assertIn(
            "XFORM_GUARD_UNDER_ARGUMENT_MAP_OUT_OF_SCOPE:read-node",
            derived.reasons,
        )


if __name__ == "__main__":
    unittest.main()
