"""Finite typed-interception extension over the shared dispatch model.

This module is research source, not the Telos implementation.  It follows the
dispatch suite ratified on 2026-11-16 (``docs/spec/lang/dispatch``:
interception.md, transformers.md, proxies.md section 3, soundness.md sections
1-6) and the mechanized calculus in ``formal/TypedInterceptionMachine.v``.

It deliberately separates:

* SiteKey: the caller's call key on the exposed surface;
* ArmKey: a declared arm selected for one exact runtime call;
* the exposed arm a transforming proxy selects in its *admitted exposed route
  set*, and the source arm recorded for it by compiler-owned ``MappedArmOf``
  derivation provenance (XFORM-CORRESPONDENCE);
* proven (``Call<S>``) versus checked (``CallSite<S>``) caller sites; and
* the result-transform algebra used to exhibit the caller-site-only
  counterexample (TI-N1/TI-N2).

There is no Rekey lookup (XFORM-NO-REKEY) and no finality-driven mediation
bypass (FINAL-INHERITANCE-ONLY, PROXY-FINAL-MEDIATED).  The module reuses
``core.select_minima``; it does not implement a second selector.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum
from itertools import product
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


class SiteMode(Enum):
    """How the caller site's result contract is established.

    PROVEN mirrors ``Call<S>``: the event carries
    ``Exposed.Result <: Site.Result`` (INT-PROVEN-SITE-RESULT,
    XFORM-PROVEN-RESULT) and delivery performs no check.  CHECKED mirrors a
    ``CallSite<S>`` that is not proven: no subtype fact is invented
    (INT-CHECKED-SITE-RESULT) and the outer boundary checks the value.
    """

    PROVEN = "proven"
    CHECKED = "checked"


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


def arm_key(arm: Arm, selector: Selector, generic: GenericId) -> ArmKey:
    return ArmKey(
        arm_id=arm.arm_id,
        selector=selector,
        generic=generic,
        arguments=arm.parameters,
        result=arm.result,
    )


def site_key(cert: CallCert) -> SiteKey:
    return SiteKey(
        selector=cert.selector,
        generic=cert.generic_descriptor,
        arguments=cert.argument_bounds,
        result=cert.result_bound,
    )


@dataclass(frozen=True)
class InvocationEvidence:
    """Opaque-in-the-language evidence modeled as a plain immutable record here.

    ``mode`` records whether ``arm.result <: site.result`` was established
    (PROVEN) or deliberately not invented (CHECKED).
    """

    site: SiteKey
    arm: ArmKey
    exact_call: DispatchKey
    mode: SiteMode = SiteMode.PROVEN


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
    mode: SiteMode = SiteMode.PROVEN,
) -> InvocationConstruction:
    """Construct Site/Arm evidence from a caller site and real selection.

    A PROVEN site must pass the full static call check (coverage, unique least
    arm, result covariance over the finite domain), and the selected arm result
    must refine the Site result.  A CHECKED site only needs the exact call to
    lie inside the Site and to select an arm; no result fact is invented.

    This is a model of the machine construction relation.  User code in the
    language must not receive a corresponding constructor.
    """

    reasons: list[str] = []
    if not world.well_formed():
        reasons.append("WORLD_INVALID")

    if mode is SiteMode.PROVEN:
        checked = check_call(world, cert)
        if not checked.ok:
            reasons.extend(checked.reasons)
    elif cert.generic_descriptor not in world.generic_descriptors:
        reasons.append("UNKNOWN_GENERIC")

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
    if mode is SiteMode.PROVEN and not world.graph.is_subtype(
        arm.result,
        cert.result_bound,
    ):
        return InvocationConstruction(
            False,
            None,
            ("ARM_RESULT_NOT_BELOW_SITE_RESULT",),
        )

    return InvocationConstruction(
        True,
        InvocationEvidence(
            site_key(cert),
            arm_key(arm, cert.selector, cert.generic_descriptor),
            exact_call,
            mode,
        ),
    )


# ---------------------------------------------------------------------------
# Uniform type maps (FA, FR) and transformed surfaces
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class TypeMap:
    """Finite table for a type map ``F: Type -> Type``.

    Rows are ``T -> F<T>``.  A transformer applies FA to every argument slot
    and FR to every result (XFORM-UNIFORM).  This is a type map, not a Rekey:
    nothing looks an arm up through it.
    """

    rows: tuple[tuple[TypeId, TypeId], ...]

    def __post_init__(self) -> None:
        sources = tuple(source for source, _ in self.rows)
        if len(set(sources)) != len(sources):
            raise ValueError("duplicate type-map source")

    def apply(self, source: TypeId) -> TypeId:
        matches = tuple(target for row, target in self.rows if row == source)
        if len(matches) != 1:
            raise KeyError(source)
        return matches[0]

    def defined(self, source: TypeId) -> bool:
        return any(row == source for row, _ in self.rows)

    @property
    def is_identity(self) -> bool:
        return all(source == target for source, target in self.rows)


def compose_type_maps(
    first: TypeMap,
    second: TypeMap,
    domain: Iterable[TypeId],
) -> TypeMap:
    """Compose two finite type maps over an explicit domain (second after first)."""

    return TypeMap(
        tuple(
            (source, second.apply(first.apply(source)))
            for source in domain
        )
    )


@dataclass(frozen=True)
class ArmTransform:
    """The pair ``(FA, FR)`` of a transforming proxy.

    ``argument_map=None`` is the identity recipe ``Same`` (TMAP-IDENTITY).
    """

    result_map: TypeMap
    argument_map: TypeMap | None = None

    @classmethod
    def result_only(cls, result_map: TypeMap) -> ArmTransform:
        return cls(result_map=result_map, argument_map=None)

    @property
    def identity_arguments(self) -> bool:
        return self.argument_map is None or self.argument_map.is_identity

    def map_arguments(
        self,
        arguments: tuple[TypeId, ...],
    ) -> tuple[TypeId, ...]:
        if self.argument_map is None:
            return arguments
        return tuple(self.argument_map.apply(item) for item in arguments)

    def map_result(self, result: TypeId) -> TypeId:
        return self.result_map.apply(result)


@dataclass(frozen=True)
class MappedArmOf:
    """Compiler-owned derivation evidence for one generated exposed arm.

    ``exposed_arm_id`` names the logical generated arm in the exposed route
    set; ``source`` is the declared source arm it was formed from.  The record
    is retained by construction (XFORM-CORRESPONDENCE); it is never recovered
    by structural search over the exposed protocol
    (XFORM-CORRESPONDENCE-NONSTRUCTURAL).
    """

    route: RouteKey
    exposed_arm_id: str
    source: Arm


@dataclass(frozen=True)
class TransformedSurface:
    """``TransformedSurface<S, FA, FR>`` over a finite source world.

    ``exposed_world`` holds the mapped route entries the VM selects in
    (SOUND-XFORM-EXPOSED-SELECT).  ``provenance`` is the MappedArmOf
    derivation for every generated arm.
    """

    source_world: DispatchWorld
    transform: ArmTransform
    exposed_world: DispatchWorld
    provenance: tuple[MappedArmOf, ...]

    def source_of(
        self,
        route: RouteKey,
        exposed_arm_id: str,
    ) -> Arm | None:
        matches = tuple(
            record.source
            for record in self.provenance
            if record.route == route
            and record.exposed_arm_id == exposed_arm_id
        )
        return matches[0] if len(matches) == 1 else None


@dataclass(frozen=True)
class TransformedSurfaceConstruction:
    ok: bool
    surface: TransformedSurface | None = None
    reasons: tuple[str, ...] = ()


def exposed_arm_id(source_arm_id: str) -> str:
    """Identity of the logical generated arm formed from one source arm."""

    return f"{source_arm_id}@exposed"


def derive_transformed_surface(
    source_world: DispatchWorld,
    transform: ArmTransform,
) -> TransformedSurfaceConstruction:
    """Form the exposed route sets of ``TransformedSurface<S, FA, FR>``.

    Every source arm ``(P1..Pn) -> R`` becomes one generated arm
    ``(FA P1..FA Pn) -> FR R`` (XFORM-UNIFORM) with retained provenance.  The
    exposed world must independently pass ordinary route-set formation
    (XFORM-ADMITTED); a map that collapses domains into ambiguity or breaks
    result monotonicity is rejected for this source surface (XFORM-FORMATION).
    """

    reasons: list[str] = []
    entries: list[RouteEntry] = []
    provenance: list[MappedArmOf] = []
    graph = source_world.graph

    for entry in source_world.entries:
        mapped_arms: list[Arm] = []
        for arm in entry.arms:
            if arm.guard is not None and not transform.identity_arguments:
                reasons.append(
                    f"XFORM_GUARD_UNDER_ARGUMENT_MAP_OUT_OF_SCOPE:{arm.arm_id}"
                )
                continue
            try:
                parameters = transform.map_arguments(arm.parameters)
                result = transform.map_result(arm.result)
            except KeyError:
                reasons.append(f"XFORM_MAP_ROW_MISSING:{arm.arm_id}")
                continue
            if any(item not in graph.types for item in parameters + (result,)):
                reasons.append(f"XFORM_MAPPED_TYPE_UNKNOWN:{arm.arm_id}")
                continue
            generated_id = exposed_arm_id(arm.arm_id)
            mapped_arms.append(
                Arm(
                    arm_id=generated_id,
                    parameters=parameters,
                    result=result,
                    binding_id=(
                        f"xform-stub:{entry.key.receiver}:{entry.key.selector}"
                    ),
                    body_digest=f"xform-stub:{arm.arm_id}",
                    guard=arm.guard,
                )
            )
            provenance.append(MappedArmOf(entry.key, generated_id, arm))
        entries.append(RouteEntry(entry.key, tuple(mapped_arms)))

    if reasons:
        return TransformedSurfaceConstruction(
            False,
            None,
            tuple(sorted(set(reasons))),
        )

    exposed_world = DispatchWorld(
        graph=graph,
        entries=tuple(entries),
        generic_descriptors=source_world.generic_descriptors,
        world_id=f"{source_world.world_id}:transformed",
    )
    if not exposed_world.well_formed():
        return TransformedSurfaceConstruction(
            False,
            None,
            ("XFORM_EXPOSED_ROUTE_SET_NOT_ADMITTED",),
        )
    return TransformedSurfaceConstruction(
        True,
        TransformedSurface(
            source_world=source_world,
            transform=transform,
            exposed_world=exposed_world,
            provenance=tuple(provenance),
        ),
    )


@dataclass(frozen=True)
class TransformationEvidence:
    """Model of ``Transformation<S, FA, FR, Site, ExposedArm>``.

    ``exposed`` is actual selected-arm evidence from the admitted exposed
    route set (XFORM-ARM-EXPOSED); ``source`` is ``ExposedArm::Source`` taken
    from MappedArmOf provenance (XFORM-SOURCE-ARM).  The source arm was not
    selected by any source dispatch (XFORM-NO-SOURCE-PRESELECT).
    """

    site: SiteKey
    exposed: ArmKey
    source: ArmKey
    exact_call: DispatchKey
    mode: SiteMode


@dataclass(frozen=True)
class TransformationConstruction:
    ok: bool
    evidence: TransformationEvidence | None = None
    reasons: tuple[str, ...] = ()


def construct_transformation(
    surface: TransformedSurface,
    cert: CallCert,
    exact_call: DispatchKey,
    mode: SiteMode = SiteMode.PROVEN,
) -> TransformationConstruction:
    """Select in the exposed route set and project the source arm.

    ``cert`` is the caller site on the exposed surface (XFORM-SITE-EXPOSED);
    ``exact_call`` carries the mapped caller arguments.
    """

    built = construct_invocation(
        surface.exposed_world,
        cert,
        exact_call,
        mode,
    )
    if not built.ok or built.evidence is None:
        return TransformationConstruction(False, None, built.reasons)

    exposed = built.evidence.arm
    route = RouteKey(exact_call.receiver, exact_call.selector)
    source = surface.source_of(route, exposed.arm_id)
    if source is None:
        return TransformationConstruction(
            False,
            None,
            ("XFORM_EXPOSED_ARM_WITHOUT_PROVENANCE",),
        )
    return TransformationConstruction(
        True,
        TransformationEvidence(
            site=built.evidence.site,
            exposed=exposed,
            source=arm_key(source, cert.selector, cert.generic_descriptor),
            exact_call=exact_call,
            mode=mode,
        ),
    )


def mapped_arm_shape_holds(
    transform: ArmTransform,
    source: ArmKey,
    exposed: ArmKey,
) -> bool:
    """``MappedArmShape source exposed`` from TypedInterceptionMachine.v."""

    try:
        return (
            source.selector == exposed.selector
            and source.generic == exposed.generic
            and exposed.arguments == transform.map_arguments(source.arguments)
            and exposed.result == transform.map_result(source.result)
        )
    except KeyError:
        return False


def transformed_static_result_alternatives(
    surface: TransformedSurface,
    cert: CallCert,
) -> tuple[TypeId, ...]:
    """Exposed arm results reachable from an exposed Site's finite domain.

    Every result comes from selection in the exposed route set.  This never
    computes ``FR(cert.result_bound)``: that is exactly the site-only
    operation the negative theorem challenges.
    """

    results: set[TypeId] = set()
    for exact_call in cert.domain(surface.exposed_world.graph):
        selected = select_minima(surface.exposed_world, exact_call)
        if selected.kind is not SelectionKind.SELECTED or selected.arm is None:
            raise ValueError("exposed call domain is not totally selected")
        results.add(selected.arm.result)
    return tuple(sorted(results))


def result_only_selection_is_image_of_source_selection(
    surface: TransformedSurface,
    exact_call: DispatchKey,
) -> bool:
    """Model check of ``result_only_exposed_selection_is_mapped_source_selection``.

    For FA = id the arm the VM selects in the exposed route set is the
    FR-image of the arm the unmediated source call would select.  Used only as
    a cross-check: the machine never preselects a source arm.
    """

    if not surface.transform.identity_arguments:
        raise ValueError("naturality check is stated for FA = id")
    exposed = select_minima(surface.exposed_world, exact_call)
    source = select_minima(surface.source_world, exact_call)
    if exposed.kind is not source.kind:
        return False
    if exposed.kind is not SelectionKind.SELECTED:
        return True
    assert exposed.arm is not None and source.arm is not None
    route = RouteKey(exact_call.receiver, exact_call.selector)
    return (
        surface.source_of(route, exposed.arm.arm_id) == source.arm
        and exposed.arm.parameters == source.arm.parameters
        and exposed.arm.result == surface.transform.map_result(source.arm.result)
    )


@dataclass(frozen=True)
class CallerResultRepresentation:
    """Finite analysis of one concrete caller Result representation.

    `semantic_bounds` are the reachable selected exposed-arm results. A
    concrete represented_result is preservation-safe when every semantic bound
    refines it. It is exact only when its finite downward closure equals the
    semantic caller acceptance relation.

    Safety is sufficient for preservation because handlers remain bounded by
    the selected exposed arm. Exactness is a precision property and must not
    be confused with the caller-site-only handler rule rejected by TI-N1.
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
    surface: TransformedSurface,
    cert: CallCert,
    represented_result: TypeId,
) -> CallerResultRepresentation:
    """Analyze a concrete exposed Site Result against exposed-arm selection."""

    return analyze_caller_result_representation(
        surface.exposed_world.graph,
        transformed_static_result_alternatives(surface, cert),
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
    surface: TransformedSurface,
    cert: CallCert,
    represented_result: TypeId,
) -> bool:
    """Preservation gate for a concrete transformed static caller Result."""

    return analyze_transformed_caller_result_representation(
        surface,
        cert,
        represented_result,
    ).sound


# ---------------------------------------------------------------------------
# Site-only counterexample algebra (TI-N1 / TI-N2)
# ---------------------------------------------------------------------------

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
    """The next proxy layer sees the enclosing retained source arm as Site."""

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
# Proceed / target-reselection model
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class ProceedSelection:
    ok: bool
    target_call: DispatchKey | None = None
    target_arm: ArmKey | None = None
    reasons: tuple[str, ...] = ()


def proceed_select(
    target_world: DispatchWorld,
    source_arm: ArmKey,
    *,
    target_receiver: TypeId,
    arguments: tuple[TypeId, ...],
) -> ProceedSelection:
    """Model Proceed as a fresh ordinary target send under the source arm.

    The retained source arm is a contract (XFORM-PROCEED-SOURCE).  The target
    may select a more specific declared arm, but not an unrelated/broader arm,
    and the selected target result must remain below the source arm result
    (``ProceedSelection`` in TypedInterceptionMachine.v).
    """

    if len(arguments) != len(source_arm.arguments):
        return ProceedSelection(
            False,
            reasons=("PROCEED_ARGUMENT_ARITY_MISMATCH",),
        )
    if not all(
        target_world.graph.is_subtype(actual, bound)
        for actual, bound in zip(arguments, source_arm.arguments)
    ):
        return ProceedSelection(
            False,
            reasons=("PROCEED_ARGUMENT_OUTSIDE_ARM",),
        )

    target_call = DispatchKey(
        receiver=target_receiver,
        selector=source_arm.selector,
        arguments=arguments,
        generic=source_arm.generic,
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
        source_arm.arguments,
    ):
        return ProceedSelection(
            False,
            target_call=target_call,
            reasons=("PROCEED_TARGET_ARM_NOT_REFINEMENT",),
        )
    if not target_world.graph.is_subtype(
        target.result,
        source_arm.result,
    ):
        return ProceedSelection(
            False,
            target_call=target_call,
            reasons=("PROCEED_TARGET_RESULT_WIDENS_ARM",),
        )

    return ProceedSelection(
        True,
        target_call,
        arm_key(target, source_arm.selector, source_arm.generic),
    )


def proceed_reselect(
    target_world: DispatchWorld,
    invocation: InvocationEvidence,
    *,
    target_receiver: TypeId,
    arguments: tuple[TypeId, ...] | None = None,
) -> ProceedSelection:
    """Plain-interception Proceed: the retained contract is the selected Arm."""

    return proceed_select(
        target_world,
        invocation.arm,
        target_receiver=target_receiver,
        arguments=(
            invocation.exact_call.arguments
            if arguments is None
            else arguments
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


def source_arm_runtime_domain(
    graph: TypeGraph,
    source_arm: ArmKey,
) -> tuple[tuple[TypeId, ...], ...]:
    """Exact runtime argument tuples admitted by a source arm's parameters."""

    return tuple(
        product(
            *(graph.runtime_subtypes(bound) for bound in source_arm.arguments)
        )
    )


def target_proof_for_source_arm(
    target_world: DispatchWorld,
    source_arm: ArmKey,
    *,
    target_receiver: TypeId,
) -> tuple[str, ...]:
    """PROXY-TARGET-PROOF for one source arm; returns failure reasons.

    The hidden target must answer a Proceed under the source arm contract for
    every exact argument tuple of the arm's finite runtime domain.  This
    discharges ``event_target_available`` of the mechanized event.
    """

    domain = source_arm_runtime_domain(target_world.graph, source_arm)
    if not domain:
        return ("TARGET_PROOF_EMPTY_SOURCE_DOMAIN",)

    reasons: set[str] = set()
    for arguments in domain:
        selected = proceed_select(
            target_world,
            source_arm,
            target_receiver=target_receiver,
            arguments=arguments,
        )
        if not selected.ok:
            reasons.update(selected.reasons)
    return tuple(sorted(reasons))


# ---------------------------------------------------------------------------
# Stacking
# ---------------------------------------------------------------------------

def same_surface_stack_chain(
    graph: TypeGraph,
    invocations: tuple[InvocationEvidence, ...],
) -> bool:
    """Check the dual-index chain for a same-surface proven proxy stack."""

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
# Finality metadata (no mediation semantics)
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class FinalityIndex:
    """Finite model of declaration finality flags.

    Finality limits inheritance/replacement only (FINAL-INHERITANCE-ONLY).
    Reflection may report it (PROXY-FINAL-METADATA), but no mediation rule
    reads it: final routes reach interceptors and transformers like any other
    (PROXY-FINAL-MEDIATED).  Negative controls attach this index to machine
    specs to show that mediation is invariant under it.
    """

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

    @classmethod
    def all_arms_final(cls, *worlds: DispatchWorld) -> FinalityIndex:
        rows: list[tuple[RouteKey, str]] = []
        for world in worlds:
            for entry in world.entries:
                for arm in entry.arms:
                    row = (entry.key, arm.arm_id)
                    if row not in rows:
                        rows.append(row)
        return cls(tuple(rows))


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
