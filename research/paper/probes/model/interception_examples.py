"""Canonical examples for the typed-interception paper.

These fixtures connect the abstract TI-N1 denotation to an admitted finite
route mapping.  They are data/construction helpers only and are not execution
evidence.

Status: AUTHORED_NOT_RUN.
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
    FiniteResultTransform,
    MappedRouteConstruction,
    ResultRekey,
    ResultRegion,
    SiteOnlySafety,
    arm_indexed_safety,
    build_result_mapped_route,
    site_only_safety,
)


@dataclass(frozen=True)
class CanonicalNegativeExample:
    graph: TypeGraph
    world: DispatchWorld
    cert: CallCert
    source_entry: RouteEntry
    mapping: ResultRekey
    mapped_route: MappedRouteConstruction
    branch_regions: tuple[ResultRegion, ...]
    transform: FiniteResultTransform
    site_only: SiteOnlySafety

    @property
    def route_admitted(self) -> bool:
        return (
            self.world.well_formed()
            and check_call(self.world, self.cert).ok
            and self.mapped_route.ok
        )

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

    The mapped route is admitted because BoxExprId and BoxStmtId both refine
    BoxResult.  The denotational transform additionally records that BoxResult
    contains a BoxMixed inhabitant.  Armwise mapping of the only runtime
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

    mapping = ResultRekey(
        (
            ("Result", "BoxResult"),
            ("ExprId", "BoxExprId"),
            ("StmtId", "BoxStmtId"),
        )
    )
    mapped = build_result_mapped_route(
        graph,
        entry,
        mapping,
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
        source_entry=entry,
        mapping=mapping,
        mapped_route=mapped,
        branch_regions=branches,
        transform=transform,
        site_only=safety,
    )
