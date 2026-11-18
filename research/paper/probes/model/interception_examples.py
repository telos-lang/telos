"""Canonical examples for the typed-interception paper.

These fixtures connect the abstract TI-N1 denotation to an admitted finite
transformed surface (exposed route set plus MappedArmOf provenance).  They are
data/construction helpers only; execution evidence lives in the tests and run
records that use them.
"""

from __future__ import annotations

from dataclasses import dataclass

from .core import (
    Arm,
    CallCert,
    DispatchWorld,
    RouteEntry,
    RouteKey,
    TypeGraph,
    check_call,
)
from .interception import (
    ArmTransform,
    FiniteResultTransform,
    ResultRegion,
    SiteOnlySafety,
    TransformedSurface,
    TransformedSurfaceConstruction,
    TypeMap,
    arm_indexed_safety,
    derive_transformed_surface,
    site_only_safety,
)


@dataclass(frozen=True)
class CanonicalNegativeExample:
    graph: TypeGraph
    world: DispatchWorld
    cert: CallCert
    exposed_cert: CallCert
    source_entry: RouteEntry
    mapping: TypeMap
    mapped_surface: TransformedSurfaceConstruction
    branch_regions: tuple[ResultRegion, ...]
    transform: FiniteResultTransform
    site_only: SiteOnlySafety

    @property
    def route_admitted(self) -> bool:
        return (
            self.world.well_formed()
            and check_call(self.world, self.cert).ok
            and self.mapped_surface.ok
            and self.mapped_surface.surface is not None
            and check_call(
                self.mapped_surface.surface.exposed_world,
                self.exposed_cert,
            ).ok
        )

    @property
    def arm_transform(self) -> ArmTransform:
        """FA = Same, FR = Box: the canonical result-only transformer."""

        return ArmTransform.result_only(self.mapping)

    @property
    def surface(self) -> TransformedSurface:
        assert self.mapped_surface.surface is not None
        return self.mapped_surface.surface

    @property
    def arm_indexed_safe(self) -> bool:
        return arm_indexed_safety(
            self.branch_regions,
            self.transform,
        )


def canonical_site_only_counterexample() -> CanonicalNegativeExample:
    """Build an admitted two-branch route plus non-join-preserving transform.

    Node is abstract in the finite runtime universe: only Expr and Stmt inhabit
    the call domain.  The broad Node -> Result arm exists to make the route
    family monotone and to define the static result bound, but no exact Node
    runtime value causes the broad arm to be selected in this fixture.

    The exposed route set of TransformedSurface<S, Same, Box> is admitted
    because BoxExprId and BoxStmtId both refine BoxResult.  ``cert`` is the
    source-surface caller site add(Node) -> Result; ``exposed_cert`` is the
    caller site on the exposed surface, add(Node) -> BoxResult
    (XFORM-SITE-EXPOSED).  The denotational transform additionally records
    that BoxResult contains a BoxMixed inhabitant (the exact runtime type
    BoxResult).  Selection in the exposed route set of the only runtime
    branches cannot produce that inhabitant.
    """

    graph = TypeGraph(
        types=(
            "Builder",
            "Node",
            "Expr",
            "Stmt",
            "Result",
            "ExprId",
            "StmtId",
            "BoxResult",
            "BoxExprId",
            "BoxStmtId",
        ),
        parents=(
            ("Expr", ("Node",)),
            ("Stmt", ("Node",)),
            ("ExprId", ("Result",)),
            ("StmtId", ("Result",)),
            ("BoxExprId", ("BoxResult",)),
            ("BoxStmtId", ("BoxResult",)),
        ),
        runtime_types=(
            "Builder",
            "Expr",
            "Stmt",
            "ExprId",
            "StmtId",
            "BoxExprId",
            "BoxStmtId",
            "BoxResult",
        ),
    )

    entry = RouteEntry(
        RouteKey("Builder", "add"),
        (
            Arm(
                "add-node",
                ("Node",),
                "Result",
                "add-node-binding",
                "add-node-body",
            ),
            Arm(
                "add-expr",
                ("Expr",),
                "ExprId",
                "add-expr-binding",
                "add-expr-body",
            ),
            Arm(
                "add-stmt",
                ("Stmt",),
                "StmtId",
                "add-stmt-binding",
                "add-stmt-body",
            ),
        ),
    )
    world = DispatchWorld(
        graph=graph,
        entries=(entry,),
    )
    cert = CallCert(
        receiver_bound="Builder",
        selector="add",
        argument_bounds=("Node",),
        result_bound="Result",
    )

    exposed_cert = CallCert(
        receiver_bound="Builder",
        selector="add",
        argument_bounds=("Node",),
        result_bound="BoxResult",
    )

    mapping = TypeMap(
        (
            ("Result", "BoxResult"),
            ("ExprId", "BoxExprId"),
            ("StmtId", "BoxStmtId"),
        )
    )
    mapped = derive_transformed_surface(
        world,
        ArmTransform.result_only(mapping),
    )

    expr_region = frozenset(("expr-id",))
    stmt_region = frozenset(("stmt-id",))
    joined_region = expr_region | stmt_region
    transform = FiniteResultTransform(
        "canonical-box",
        (
            (expr_region, frozenset(("box-expr",))),
            (stmt_region, frozenset(("box-stmt",))),
            (
                joined_region,
                frozenset(
                    ("box-expr", "box-stmt", "box-mixed")
                ),
            ),
        ),
    )
    branches = (expr_region, stmt_region)
    safety = site_only_safety(
        branches,
        transform,
    )

    return CanonicalNegativeExample(
        graph=graph,
        world=world,
        cert=cert,
        exposed_cert=exposed_cert,
        source_entry=entry,
        mapping=mapping,
        mapped_surface=mapped,
        branch_regions=branches,
        transform=transform,
        site_only=safety,
    )
