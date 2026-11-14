"""Finite typed-interception extension over the shared dispatch model.

This module is research source, not the Telos implementation.  It deliberately
separates three things that are easy to conflate:

* SiteKey: the caller's static call contract;
* ArmKey: the declared arm selected for one exact runtime call; and
* result-transform algebra used to exhibit the caller-site-only counterexample.

The module reuses core.select_minima.  It does not implement a second selector.
Authored during the paper reorganization; intentionally not executed here.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Iterable, TypeAlias

from .core import (
    Arm,
    CallCert,
    DispatchKey,
    DispatchWorld,
    GenericId,
    RouteEntry,
    RouteKey,
    SelectionKind,
    Selector,
    TypeGraph,
    TypeId,
    check_call,
    select_minima,
)


@dataclass(frozen=True)
class SiteKey:
    selector: Selector
    generic: GenericId
    arguments: tuple[TypeId, ...]
    result: TypeId


@dataclass(frozen=True)
class ArmKey:
    arm_id: str
    selector: Selector
    generic: GenericId
    arguments: tuple[TypeId, ...]
    result: TypeId


@dataclass(frozen=True)
class InvocationEvidence:
    """Opaque-in-the-language evidence modeled as a plain immutable record here."""

    site: SiteKey
    arm: ArmKey
    exact_call: DispatchKey


@dataclass(frozen=True)
class InvocationConstruction:
    ok: bool
    evidence: InvocationEvidence | None = None
    reasons: tuple[str, ...] = ()


def _exact_call_within_site(
    graph: TypeGraph,
    cert: CallCert,
    exact_call: DispatchKey,
) -> bool:
    return (
        exact_call.selector == cert.selector
        and exact_call.generic == cert.generic_descriptor
        and graph.is_subtype(exact_call.receiver, cert.receiver_bound)
        and len(exact_call.arguments) == len(cert.argument_bounds)
        and all(
            graph.is_subtype(actual, bound)
            for actual, bound in zip(
                exact_call.arguments,
                cert.argument_bounds,
            )
        )
    )


def construct_invocation(
    world: DispatchWorld,
    cert: CallCert,
    exact_call: DispatchKey,
) -> InvocationConstruction:
    """Construct Site/Arm evidence from a satisfied static call and real selection.

    This is a model of the machine construction relation.  User code in the
    language must not receive a corresponding constructor.
    """

    reasons: list[str] = []
    if not world.well_formed():
        reasons.append("WORLD_INVALID")

    checked = check_call(world, cert)
    if not checked.ok:
        reasons.extend(checked.reasons)

    if not _exact_call_within_site(world.graph, cert, exact_call):
        reasons.append("EXACT_CALL_OUTSIDE_SITE")
    elif exact_call not in cert.domain(world.graph):
        reasons.append("EXACT_CALL_NOT_IN_FINITE_DOMAIN")

    selection = select_minima(world, exact_call)
    if selection.kind is not SelectionKind.SELECTED or selection.arm is None:
        reasons.append(f"ARM_{selection.kind.value.upper()}")

    if reasons:
        return InvocationConstruction(
            False,
            None,
            tuple(sorted(set(reasons))),
        )

    arm = selection.arm
    assert arm is not None
    if not world.graph.is_subtype(arm.result, cert.result_bound):
        return InvocationConstruction(
            False,
            None,
            ("ARM_RESULT_NOT_BELOW_SITE_RESULT",),
        )

    site = SiteKey(
        selector=cert.selector,
        generic=cert.generic_descriptor,
        arguments=cert.argument_bounds,
        result=cert.result_bound,
    )
    arm_key = ArmKey(
        arm_id=arm.arm_id,
        selector=cert.selector,
        generic=cert.generic_descriptor,
        arguments=arm.parameters,
        result=arm.result,
    )
    return InvocationConstruction(
        True,
        InvocationEvidence(site, arm_key, exact_call),
    )


@dataclass(frozen=True)
class ResultRekey:
    """Finite result mapping used by the reference model.

    Rows are source-result -> target-result.  The route/surface formation layer
    must separately establish that mapped arms remain well formed.
    """

    rows: tuple[tuple[TypeId, TypeId], ...]

    def __post_init__(self) -> None:
        sources = tuple(source for source, _ in self.rows)
        if len(set(sources)) != len(sources):
            raise ValueError("duplicate result rekey source")

    def apply(self, source: TypeId) -> TypeId:
        matches = tuple(target for row, target in self.rows if row == source)
        if len(matches) != 1:
            raise KeyError(source)
        return matches[0]

    def route_monotone(
        self,
        graph: TypeGraph,
        entry: RouteEntry,
    ) -> bool:
        try:
            mapped = {
                arm.arm_id: self.apply(arm.result)
                for arm in entry.arms
            }
        except KeyError:
            return False

        for specific in entry.arms:
            for broad in entry.arms:
                if specific.arm_id == broad.arm_id:
                    continue
                if graph.vector_leq(
                    specific.parameters,
                    broad.parameters,
                ) and not graph.is_subtype(
                    mapped[specific.arm_id],
                    mapped[broad.arm_id],
                ):
                    return False
        return True


@dataclass(frozen=True)
class RekeyedArm:
    source_arm_id: str
    selector: Selector
    generic: GenericId
    arguments: tuple[TypeId, ...]
    result: TypeId


def rekey_selected_arm(
    invocation: InvocationEvidence,
    mapping: ResultRekey,
) -> RekeyedArm:
    return RekeyedArm(
        source_arm_id=invocation.arm.arm_id,
        selector=invocation.arm.selector,
        generic=invocation.arm.generic,
        arguments=invocation.arm.arguments,
        result=mapping.apply(invocation.arm.result),
    )


def transformed_static_result_alternatives(
    world: DispatchWorld,
    cert: CallCert,
    mapping: ResultRekey,
) -> tuple[TypeId, ...]:
    """Return finite mapped arm-result alternatives reachable from the Site.

    This intentionally does not compute mapping.apply(cert.result_bound):
    that is exactly the site-only operation the negative theorem challenges.
    """

    results: set[TypeId] = set()
    for exact_call in cert.domain(world.graph):
        selected = select_minima(world, exact_call)
        if selected.kind is not SelectionKind.SELECTED or selected.arm is None:
            raise ValueError("static call domain is not totally selected")
        results.add(mapping.apply(selected.arm.result))
    return tuple(sorted(results))


@dataclass(frozen=True)
class CallerResultRepresentation:
    """Finite analysis of one concrete caller Result representation.

    `semantic_bounds` are the armwise reachable mapped results. A concrete
    represented_result is preservation-safe when every semantic bound refines
    it. It is exact only when its finite downward closure equals the semantic
    caller acceptance relation.

    Safety is sufficient for preservation because handlers remain Arm-indexed.
    Exactness is a precision property and must not be confused with the
    caller-site-only handler rule rejected by TI-N1.
    """

    semantic_bounds: tuple[TypeId, ...]
    represented_result: TypeId
    sound: bool
    exact: bool
    spurious_types: tuple[TypeId, ...]
    uncovered_bounds: tuple[TypeId, ...]


def analyze_caller_result_representation(
    graph: TypeGraph,
    semantic_bounds: tuple[TypeId, ...],
    represented_result: TypeId,
) -> CallerResultRepresentation:
    """Compare finite semantic caller acceptance with one nominal Result type."""

    unique_bounds = tuple(sorted(set(semantic_bounds)))
    if not unique_bounds:
        raise ValueError("caller result representation needs semantic bounds")
    if represented_result not in graph.types:
        raise ValueError("represented caller result is outside the type universe")
    if any(bound not in graph.types for bound in unique_bounds):
        raise ValueError("semantic caller bound is outside the type universe")

    uncovered = tuple(
        bound
        for bound in unique_bounds
        if not graph.is_subtype(bound, represented_result)
    )
    spurious = tuple(
        candidate
        for candidate in graph.types
        if graph.is_subtype(candidate, represented_result)
        and not any(
            graph.is_subtype(candidate, bound)
            for bound in unique_bounds
        )
    )
    sound = not uncovered
    return CallerResultRepresentation(
        semantic_bounds=unique_bounds,
        represented_result=represented_result,
        sound=sound,
        exact=sound and not spurious,
        spurious_types=spurious,
        uncovered_bounds=uncovered,
    )


def analyze_transformed_caller_result_representation(
    world: DispatchWorld,
    cert: CallCert,
    mapping: ResultRekey,
    represented_result: TypeId,
) -> CallerResultRepresentation:
    """Analyze the production-style Result type for an armwise mapped call."""

    return analyze_caller_result_representation(
        world.graph,
        transformed_static_result_alternatives(
            world,
            cert,
            mapping,
        ),
        represented_result,
    )


def exact_nominal_caller_result_representatives(
    graph: TypeGraph,
    semantic_bounds: tuple[TypeId, ...],
) -> tuple[TypeId, ...]:
    """Return finite nominal types whose downward closure is exactly semantic."""

    return tuple(
        candidate
        for candidate in graph.types
        if analyze_caller_result_representation(
            graph,
            semantic_bounds,
            candidate,
        ).exact
    )


def transformed_result_representation_is_safe(
    world: DispatchWorld,
    cert: CallCert,
    mapping: ResultRekey,
    represented_result: TypeId,
) -> bool:
    """Preservation gate for a concrete transformed static caller Result."""

    return analyze_transformed_caller_result_representation(
        world,
        cert,
        mapping,
        represented_result,
    ).sound


def rekey_result_within_transformed_site(
    graph: TypeGraph,
    world: DispatchWorld,
    cert: CallCert,
    invocation: InvocationEvidence,
    mapping: ResultRekey,
) -> bool:
    rekeyed = rekey_selected_arm(invocation, mapping)
    alternatives = transformed_static_result_alternatives(
        world,
        cert,
        mapping,
    )
    return any(
        graph.is_subtype(rekeyed.result, candidate)
        for candidate in alternatives
    )


ResultAtom: TypeAlias = str
ResultRegion: TypeAlias = frozenset[ResultAtom]


def join_regions(regions: Iterable[ResultRegion]) -> ResultRegion:
    joined: set[ResultAtom] = set()
    for region in regions:
        joined.update(region)
    return frozenset(joined)


@dataclass(frozen=True)
class FiniteResultTransform:
    """A finite denotational transform for the TI-N1/TI-N2 experiments."""

    name: str
    rows: tuple[tuple[ResultRegion, ResultRegion], ...]

    def __post_init__(self) -> None:
        sources = tuple(source for source, _ in self.rows)
        if len(set(sources)) != len(sources):
            raise ValueError("duplicate transform input region")

    def apply(self, region: ResultRegion) -> ResultRegion:
        matches = tuple(
            target
            for source, target in self.rows
            if source == region
        )
        if len(matches) != 1:
            raise KeyError(region)
        return matches[0]

    def monotone_on(
        self,
        regions: Iterable[ResultRegion],
    ) -> bool:
        values = tuple(regions)
        for left in values:
            for right in values:
                if left <= right:
                    try:
                        if not self.apply(left) <= self.apply(right):
                            return False
                    except KeyError:
                        return False
        return True


@dataclass(frozen=True)
class SiteOnlySafety:
    site_input: ResultRegion
    site_output: ResultRegion
    armwise_output: ResultRegion
    witness_atoms: ResultRegion

    @property
    def safe(self) -> bool:
        return not self.witness_atoms


def site_only_safety(
    branch_results: tuple[ResultRegion, ...],
    transform: FiniteResultTransform,
) -> SiteOnlySafety:
    """Check F(join Ri) <: join F(Ri) as finite set inclusion."""

    if not branch_results:
        raise ValueError("negative theorem needs at least one branch")
    site_input = join_regions(branch_results)
    site_output = transform.apply(site_input)
    armwise_output = join_regions(
        transform.apply(result)
        for result in branch_results
    )
    return SiteOnlySafety(
        site_input=site_input,
        site_output=site_output,
        armwise_output=armwise_output,
        witness_atoms=frozenset(site_output - armwise_output),
    )


def arm_indexed_safety(
    branch_results: tuple[ResultRegion, ...],
    transform: FiniteResultTransform,
) -> bool:
    """Every F(Ri) is included in the armwise transformed caller result."""

    armwise_output = join_regions(
        transform.apply(result)
        for result in branch_results
    )
    return all(
        transform.apply(result) <= armwise_output
        for result in branch_results
    )


def site_from_arm(arm: ArmKey) -> SiteKey:
    """The next same-surface proxy layer sees the prior selected arm as Site."""

    return SiteKey(
        selector=arm.selector,
        generic=arm.generic,
        arguments=arm.arguments,
        result=arm.result,
    )


def same_surface_stack_aligned(
    outer: InvocationEvidence,
    inner: InvocationEvidence,
) -> bool:
    return inner.site == site_from_arm(outer.arm)


# ---------------------------------------------------------------------------
# Arm-correspondence model
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class ResultMappedArm:
    """One target-surface arm corresponding to one source declared arm."""

    source_arm_id: str
    parameters: tuple[TypeId, ...]
    source_result: TypeId
    target_result: TypeId


@dataclass(frozen=True)
class ResultMappedRoute:
    """Finite armwise result mapping for one exact route entry.

    The source arm identity is retained as correspondence evidence.  Target
    binding/body identity is intentionally absent: this object models the
    structural surface relation, not executable code generation.
    """

    route: RouteKey
    arms: tuple[ResultMappedArm, ...]

    def corresponding(
        self,
        arm: ArmKey,
    ) -> tuple[ResultMappedArm, ...]:
        if arm.selector != self.route.selector:
            return ()
        return tuple(
            candidate
            for candidate in self.arms
            if candidate.source_arm_id == arm.arm_id
            and candidate.parameters == arm.arguments
            and candidate.source_result == arm.result
        )

    def well_formed(self, graph: TypeGraph) -> bool:
        if len({arm.source_arm_id for arm in self.arms}) != len(self.arms):
            return False
        if any(
            arm.source_result not in graph.types
            or arm.target_result not in graph.types
            or any(parameter not in graph.types for parameter in arm.parameters)
            for arm in self.arms
        ):
            return False

        for specific in self.arms:
            for broad in self.arms:
                if specific.source_arm_id == broad.source_arm_id:
                    continue
                if graph.vector_leq(
                    specific.parameters,
                    broad.parameters,
                ) and not graph.is_subtype(
                    specific.target_result,
                    broad.target_result,
                ):
                    return False
        return True


@dataclass(frozen=True)
class MappedRouteConstruction:
    ok: bool
    route: ResultMappedRoute | None = None
    reasons: tuple[str, ...] = ()


def build_result_mapped_route(
    graph: TypeGraph,
    entry: RouteEntry,
    mapping: ResultRekey,
) -> MappedRouteConstruction:
    """Build the armwise target route, failing closed on incomplete mapping."""

    arms: list[ResultMappedArm] = []
    missing: list[str] = []
    for arm in entry.arms:
        try:
            target_result = mapping.apply(arm.result)
        except KeyError:
            missing.append(arm.arm_id)
            continue
        arms.append(
            ResultMappedArm(
                source_arm_id=arm.arm_id,
                parameters=arm.parameters,
                source_result=arm.result,
                target_result=target_result,
            )
        )

    if missing:
        return MappedRouteConstruction(
            False,
            None,
            tuple(
                f"REKEY_RESULT_MISSING:{arm_id}"
                for arm_id in sorted(missing)
            ),
        )

    route = ResultMappedRoute(entry.key, tuple(arms))
    if not route.well_formed(graph):
        return MappedRouteConstruction(
            False,
            None,
            ("MAPPED_ROUTE_NOT_MONOTONE_OR_WELL_FORMED",),
        )
    return MappedRouteConstruction(True, route)


@dataclass(frozen=True)
class RekeyConstruction:
    ok: bool
    target: RekeyedArm | None = None
    reasons: tuple[str, ...] = ()


def rekey_in_mapped_route(
    invocation: InvocationEvidence,
    mapped_route: ResultMappedRoute,
) -> RekeyConstruction:
    """Resolve Rekey from the actual Arm, never from the caller Site."""

    matches = mapped_route.corresponding(invocation.arm)
    if len(matches) != 1:
        return RekeyConstruction(
            False,
            None,
            ("REKEY_CORRESPONDING_ARM_NOT_UNIQUE",),
        )
    mapped = matches[0]
    return RekeyConstruction(
        True,
        RekeyedArm(
            source_arm_id=mapped.source_arm_id,
            selector=invocation.arm.selector,
            generic=invocation.arm.generic,
            arguments=mapped.parameters,
            result=mapped.target_result,
        ),
    )


def compose_result_rekeys(
    first: ResultRekey,
    second: ResultRekey,
    source_results: Iterable[TypeId],
) -> ResultRekey:
    """Compose two finite result maps over an explicit source-result domain."""

    rows: list[tuple[TypeId, TypeId]] = []
    for source in source_results:
        middle = first.apply(source)
        target = second.apply(middle)
        rows.append((source, target))
    return ResultRekey(tuple(rows))


def rekey_composition_holds(
    invocation: InvocationEvidence,
    first: ResultRekey,
    second: ResultRekey,
) -> bool:
    composed = compose_result_rekeys(
        first,
        second,
        (invocation.arm.result,),
    )
    return (
        second.apply(first.apply(invocation.arm.result))
        == composed.apply(invocation.arm.result)
    )


# ---------------------------------------------------------------------------
# Proceed / target-reselection model
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class ProceedSelection:
    ok: bool
    target_call: DispatchKey | None = None
    target_arm: ArmKey | None = None
    reasons: tuple[str, ...] = ()


def proceed_reselect(
    target_world: DispatchWorld,
    invocation: InvocationEvidence,
    *,
    target_receiver: TypeId,
    arguments: tuple[TypeId, ...] | None = None,
) -> ProceedSelection:
    """Model Proceed as a fresh ordinary target send.

    The retained Arm is a contract.  The target is allowed to select a more
    specific declared arm, but not an unrelated/broader arm, and the selected
    target result must remain below the retained Arm result.
    """

    actual_arguments = (
        invocation.exact_call.arguments
        if arguments is None
        else arguments
    )
    if len(actual_arguments) != len(invocation.arm.arguments):
        return ProceedSelection(
            False,
            reasons=("PROCEED_ARGUMENT_ARITY_MISMATCH",),
        )
    if not all(
        target_world.graph.is_subtype(actual, bound)
        for actual, bound in zip(
            actual_arguments,
            invocation.arm.arguments,
        )
    ):
        return ProceedSelection(
            False,
            reasons=("PROCEED_ARGUMENT_OUTSIDE_ARM",),
        )

    target_call = DispatchKey(
        receiver=target_receiver,
        selector=invocation.arm.selector,
        arguments=actual_arguments,
        generic=invocation.arm.generic,
    )
    selected = select_minima(target_world, target_call)
    if selected.kind is not SelectionKind.SELECTED or selected.arm is None:
        return ProceedSelection(
            False,
            target_call=target_call,
            reasons=(
                "PROCEED_TARGET_" + selected.kind.value.upper(),
            ),
        )

    target = selected.arm
    if not target_world.graph.vector_leq(
        target.parameters,
        invocation.arm.arguments,
    ):
        return ProceedSelection(
            False,
            target_call=target_call,
            reasons=("PROCEED_TARGET_ARM_NOT_REFINEMENT",),
        )
    if not target_world.graph.is_subtype(
        target.result,
        invocation.arm.result,
    ):
        return ProceedSelection(
            False,
            target_call=target_call,
            reasons=("PROCEED_TARGET_RESULT_WIDENS_ARM",),
        )

    return ProceedSelection(
        True,
        target_call,
        ArmKey(
            arm_id=target.arm_id,
            selector=invocation.arm.selector,
            generic=invocation.arm.generic,
            arguments=target.parameters,
            result=target.result,
        ),
    )


def proceed_result_refines_site(
    graph: TypeGraph,
    invocation: InvocationEvidence,
    selected: ProceedSelection,
) -> bool:
    if not selected.ok or selected.target_arm is None:
        return False
    return (
        graph.is_subtype(
            selected.target_arm.result,
            invocation.arm.result,
        )
        and graph.is_subtype(
            invocation.arm.result,
            invocation.site.result,
        )
        and graph.is_subtype(
            selected.target_arm.result,
            invocation.site.result,
        )
    )


# ---------------------------------------------------------------------------
# Stacking
# ---------------------------------------------------------------------------

def same_surface_stack_chain(
    graph: TypeGraph,
    invocations: tuple[InvocationEvidence, ...],
) -> bool:
    """Check the dual-index chain for a same-surface proxy stack."""

    if not invocations:
        return True

    for invocation in invocations:
        if not graph.is_subtype(
            invocation.arm.result,
            invocation.site.result,
        ):
            return False

    for outer, inner in zip(invocations, invocations[1:]):
        if inner.site != site_from_arm(outer.arm):
            return False

    return graph.is_subtype(
        invocations[-1].arm.result,
        invocations[0].site.result,
    )


# ---------------------------------------------------------------------------
# Finality boundary
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class FinalityIndex:
    """Finite model of exact target-final selected arms."""

    rows: tuple[tuple[RouteKey, str], ...] = ()

    def __post_init__(self) -> None:
        if len(set(self.rows)) != len(self.rows):
            raise ValueError("duplicate finality row")

    def is_final(
        self,
        route: RouteKey,
        arm_id: str,
    ) -> bool:
        return (route, arm_id) in self.rows


@dataclass(frozen=True)
class InterceptionEntry:
    ok: bool
    intercepted: bool
    invocation: InvocationEvidence | None = None
    reasons: tuple[str, ...] = ()


def construct_interception_entry(
    world: DispatchWorld,
    cert: CallCert,
    exact_call: DispatchKey,
    finality: FinalityIndex = FinalityIndex(),
) -> InterceptionEntry:
    """Construct invocation evidence or bypass a final arm in this same world.

    This helper predates the two-surface fixed-surface machine. It is valid for
    probes where the selected source/proxy arm is also the arm whose finality
    governs bypass. When proxy/source and target surfaces can select different
    arms, use interception_machine.build_machine_context(), which performs an
    ordinary target selection first and classifies finality on that target arm.
    """

    built = construct_invocation(world, cert, exact_call)
    if not built.ok or built.evidence is None:
        return InterceptionEntry(
            False,
            False,
            None,
            built.reasons,
        )

    route = RouteKey(exact_call.receiver, exact_call.selector)
    if finality.is_final(route, built.evidence.arm.arm_id):
        return InterceptionEntry(
            True,
            False,
            built.evidence,
            ("TARGET_FINAL_BYPASS",),
        )
    return InterceptionEntry(
        True,
        True,
        built.evidence,
    )


def mapped_route_preserves_final_arms(
    source: RouteEntry,
    mapped: ResultMappedRoute,
    finality: FinalityIndex,
) -> bool:
    """Check same-route final-arm result identity under a result mapping.

    This is a bounded same-surface structural control. The operational machine
    does not use it to decide target finality when source and target surfaces
    differ; there the selected entry target arm is authoritative.
    """

    mapped_by_id = {
        arm.source_arm_id: arm
        for arm in mapped.arms
    }
    for source_arm in source.arms:
        if not finality.is_final(source.key, source_arm.arm_id):
            continue
        target = mapped_by_id.get(source_arm.arm_id)
        if target is None:
            return False
        if (
            target.parameters != source_arm.parameters
            or target.target_result != source_arm.result
        ):
            return False
    return True


# ---------------------------------------------------------------------------
# Symbolic-rest synthesis boundary
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class RestClauseStub:
    """One symbolic stub that derives exact call keys from incoming selectors."""

    clause_id: str
    receiver_bound: TypeId
    argument_bounds: tuple[TypeId, ...]
    result_bound: TypeId
    generic: GenericId = None

    @property
    def generated_stub_count(self) -> int:
        return 1

    def site_cert(
        self,
        exact_selector: Selector,
    ) -> CallCert:
        return CallCert(
            receiver_bound=self.receiver_bound,
            selector=exact_selector,
            argument_bounds=self.argument_bounds,
            result_bound=self.result_bound,
            generic_descriptor=self.generic,
            cert_id=f"{self.clause_id}:{exact_selector}",
        )


def construct_rest_invocation(
    world: DispatchWorld,
    stub: RestClauseStub,
    exact_call: DispatchKey,
) -> InvocationConstruction:
    """Resolve one symbolic rest stub using the exact incoming selector."""

    cert = stub.site_cert(exact_call.selector)
    return construct_invocation(
        world,
        cert,
        exact_call,
    )


def rest_invocation_uses_exact_selector(
    invocation: InvocationEvidence,
    incoming_selector: Selector,
) -> bool:
    return (
        invocation.site.selector == incoming_selector
        and invocation.arm.selector == incoming_selector
        and invocation.exact_call.selector == incoming_selector
    )
