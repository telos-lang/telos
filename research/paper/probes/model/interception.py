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
    CallCert,
    DispatchKey,
    DispatchWorld,
    GenericId,
    RouteEntry,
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
