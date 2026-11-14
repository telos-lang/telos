"""Executable validation layer for structural certificates and resolved worlds."""

from __future__ import annotations

from dataclasses import dataclass
from typing import TypeAlias

from .core import DispatchWorld, RouteKey, SelectionKind
from .decisions import (
    Decision,
    DecisionKind,
    ReasonCode,
    WorkBudget,
    combine_decisions,
)
from .projection import (
    BindingMetadata,
    ProjectedWorld,
    ProjectionResult,
    ResolvedWorld,
    project_world,
)
from .semantic import ExactCall, StructuralCallCert, select_exact_call


@dataclass(frozen=True)
class DirectDependency:
    cert_id: str
    exact_call: ExactCall
    binding_id: str
    body_id: str
    body_digest: str
    inline_digest: str | None = None


@dataclass(frozen=True)
class AbsentDependency:
    cert_id: str
    route: RouteKey


ResearchDependency: TypeAlias = (
    StructuralCallCert | DirectDependency | AbsentDependency
)


@dataclass(frozen=True)
class CandidateValidation:
    decision: Decision
    world: ProjectedWorld | None = None


def _budget_or_default(budget: WorkBudget | None) -> WorkBudget:
    return budget if budget is not None else WorkBudget()


def check_semantic_call(
    world: DispatchWorld,
    cert: StructuralCallCert,
    budget: WorkBudget | None = None,
) -> Decision:
    """Check one structural Call certificate against semantic selection."""

    budget = _budget_or_default(budget)
    formation = cert.formation_errors(world.graph)
    if formation:
        return Decision.reject(*formation)
    if cert.generic not in world.generic_descriptors:
        return Decision.unknown(ReasonCode.UNKNOWN_GENERIC)
    if cert.receiver_bound not in world.graph.types:
        return Decision.reject(ReasonCode.UNKNOWN_TYPE)
    if cert.result_bound not in world.graph.types:
        return Decision.reject(ReasonCode.UNKNOWN_TYPE)
    if any(bound not in world.graph.types for bound in cert.argument_bounds):
        return Decision.reject(ReasonCode.UNKNOWN_TYPE)

    rejected: list[str] = []
    unknown: list[str] = []
    for call in cert.exact_domain:
        if not budget.consume():
            unknown.append(ReasonCode.RESOURCE_EXHAUSTED.value)
            break
        selection = select_exact_call(world, call)
        if selection.kind is SelectionKind.MISS:
            rejected.append(ReasonCode.UNCOVERED_TUPLE.value)
        elif selection.kind is SelectionKind.AMBIGUOUS:
            rejected.append(ReasonCode.AMBIGUOUS_LEAST.value)
        elif selection.kind is SelectionKind.UNKNOWN:
            unknown.append(ReasonCode.UNKNOWN_CONDITION.value)
        elif selection.arm is None:
            rejected.append(ReasonCode.UNCOVERED_TUPLE.value)
        elif not world.graph.is_subtype(selection.arm.result, cert.result_bound):
            rejected.append(ReasonCode.RESULT_WIDENING.value)

    if rejected:
        return Decision.reject(*rejected)
    if unknown:
        return Decision.unknown(*unknown)
    return Decision.accept()


def check_resolved_call_point(
    world: ResolvedWorld,
    cert: StructuralCallCert,
    call: ExactCall,
    budget: WorkBudget | None = None,
) -> Decision:
    """Check one captured structural call against one resolved row."""

    budget = _budget_or_default(budget)
    formation = cert.formation_errors(world.graph)
    if formation:
        return Decision.reject(*formation)
    if not budget.consume():
        return Decision.unknown(ReasonCode.RESOURCE_EXHAUSTED)
    if call not in cert.exact_domain:
        return Decision.reject(ReasonCode.UNCOVERED_TUPLE)
    binding = world.resolve_exact(call)
    if binding is None:
        return Decision.reject(ReasonCode.UNCOVERED_TUPLE)
    reasons: list[str] = []
    if binding.receiver_bound != call.receiver:
        reasons.append(ReasonCode.RECEIVER_PROVENANCE_MISMATCH.value)
    if not world.graph.vector_leq(call.arguments, binding.argument_bounds):
        reasons.append(ReasonCode.ARGUMENT_DOMAIN_MISMATCH.value)
    if not world.graph.is_subtype(binding.result, cert.result_bound):
        reasons.append(ReasonCode.RESULT_WIDENING.value)
    return Decision.reject(*reasons) if reasons else Decision.accept()


def check_resolved_call(
    world: ResolvedWorld,
    cert: StructuralCallCert,
    budget: WorkBudget | None = None,
) -> Decision:
    """Check the resolved-row representation without decoding lookup keys."""

    budget = _budget_or_default(budget)
    formation = cert.formation_errors(world.graph)
    if formation:
        return Decision.reject(*formation)
    if cert.generic not in world.generic_descriptors:
        return Decision.unknown(ReasonCode.UNKNOWN_GENERIC)

    rejected: list[str] = []
    unknown: list[str] = []
    for call in cert.exact_domain:
        if not budget.consume():
            unknown.append(ReasonCode.RESOURCE_EXHAUSTED.value)
            break
        binding = world.resolve_exact(call)
        if binding is None:
            rejected.append(ReasonCode.UNCOVERED_TUPLE.value)
            continue
        if binding.receiver_bound != call.receiver:
            rejected.append(ReasonCode.RECEIVER_PROVENANCE_MISMATCH.value)
        if not world.graph.vector_leq(call.arguments, binding.argument_bounds):
            rejected.append(ReasonCode.ARGUMENT_DOMAIN_MISMATCH.value)
        if not world.graph.is_subtype(binding.result, cert.result_bound):
            rejected.append(ReasonCode.RESULT_WIDENING.value)

    if rejected:
        return Decision.reject(*rejected)
    if unknown:
        return Decision.unknown(*unknown)
    return Decision.accept()


def check_absent_dependency(
    world: DispatchWorld,
    dependency: AbsentDependency,
    budget: WorkBudget | None = None,
) -> Decision:
    budget = _budget_or_default(budget)
    if not budget.consume():
        return Decision.unknown(ReasonCode.RESOURCE_EXHAUSTED)
    if dependency.route.receiver not in world.graph.types:
        return Decision.reject(ReasonCode.UNKNOWN_TYPE)
    entry = world.entry(
        dependency.route.receiver,
        dependency.route.selector,
    )
    if entry is not None:
        return Decision.reject(ReasonCode.ABSENCE_INVALIDATED)
    return Decision.accept()


def check_semantic_dependency(
    world: DispatchWorld,
    dependency: ResearchDependency,
    budget: WorkBudget | None = None,
) -> Decision:
    if isinstance(dependency, StructuralCallCert):
        return check_semantic_call(world, dependency, budget)
    if isinstance(dependency, AbsentDependency):
        return check_absent_dependency(world, dependency, budget)
    return Decision.accept()


def check_direct_dependency(
    world: ResolvedWorld,
    dependency: DirectDependency,
    budget: WorkBudget | None = None,
) -> Decision:
    budget = _budget_or_default(budget)
    if not budget.consume():
        return Decision.unknown(ReasonCode.RESOURCE_EXHAUSTED)
    binding = world.resolve_exact(dependency.exact_call)
    if binding is None:
        return Decision.reject(ReasonCode.DIRECT_TARGET_MISSING_OR_DUPLICATE)
    reasons: list[str] = []
    if binding.binding_id != dependency.binding_id:
        reasons.append(ReasonCode.DIRECT_BINDING_CHANGED.value)
    if binding.body_id != dependency.body_id:
        reasons.append(ReasonCode.DIRECT_BODY_CHANGED.value)
    if binding.body_digest != dependency.body_digest:
        reasons.append(ReasonCode.DIRECT_BODY_CHANGED.value)
    if binding.inline_digest != dependency.inline_digest:
        reasons.append(ReasonCode.DIRECT_INLINE_BODY_CHANGED.value)
    return Decision.reject(*reasons) if reasons else Decision.accept()


def check_resolved_dependency(
    world: ResolvedWorld,
    dependency: ResearchDependency,
    budget: WorkBudget | None = None,
) -> Decision:
    if isinstance(dependency, StructuralCallCert):
        return check_resolved_call(world, dependency, budget)
    if isinstance(dependency, DirectDependency):
        return check_direct_dependency(world, dependency, budget)
    # Absence is a semantic route-table fact and was already checked before
    # projection. It has no resolved row to validate.
    return Decision.accept()


def check_resolved_dependencies(
    world: ResolvedWorld,
    dependencies: tuple[ResearchDependency, ...],
    budget: WorkBudget | None = None,
) -> Decision:
    budget = _budget_or_default(budget)
    return combine_decisions(
        tuple(
            check_resolved_dependency(world, dependency, budget)
            for dependency in dependencies
        )
    )


def collect_exact_calls(
    dependencies: tuple[ResearchDependency, ...],
) -> tuple[ExactCall, ...]:
    """Collect the finite projection domain while preserving first provenance."""

    ordered: list[ExactCall] = []
    seen: set[ExactCall] = set()
    for dependency in dependencies:
        if isinstance(dependency, StructuralCallCert):
            calls = dependency.exact_domain
        elif isinstance(dependency, DirectDependency):
            calls = (dependency.exact_call,)
        else:
            calls = ()
        for call in calls:
            if call not in seen:
                seen.add(call)
                ordered.append(call)
    return tuple(ordered)


def validate_candidate(
    candidate: DispatchWorld,
    metadata: tuple[BindingMetadata, ...],
    dependencies: tuple[ResearchDependency, ...],
    *,
    current: ProjectedWorld | None = None,
    resolved_world_id: str | None = None,
    budget: WorkBudget | None = None,
) -> CandidateValidation:
    """Validate, project, then revalidate one candidate world.

    This is an abstract research transaction. It deliberately checks both the
    semantic selector and the resolved-row representation, making projection
    disagreement a non-accepting outcome.
    """

    budget = _budget_or_default(budget)
    if current is not None and candidate.graph != current.semantic.graph:
        return CandidateValidation(
            Decision.reject(ReasonCode.TYPE_UNIVERSE_CHANGED)
        )
    if (
        current is not None
        and candidate.generic_descriptors
        != current.semantic.generic_descriptors
    ):
        return CandidateValidation(
            Decision.reject(ReasonCode.GENERIC_UNIVERSE_CHANGED)
        )
    if not candidate.well_formed():
        return CandidateValidation(Decision.reject(ReasonCode.WORLD_INVALID))

    semantic_decisions = [
        check_semantic_dependency(candidate, dependency, budget)
        for dependency in dependencies
    ]
    semantic = combine_decisions(tuple(semantic_decisions))
    if semantic.kind is not DecisionKind.ACCEPT:
        return CandidateValidation(semantic)

    projection: ProjectionResult = project_world(
        candidate,
        metadata,
        collect_exact_calls(dependencies),
        resolved_world_id=resolved_world_id,
    )
    if not projection.decision.accepted or projection.world is None:
        return CandidateValidation(projection.decision)

    resolved = check_resolved_dependencies(
        projection.world.resolved,
        dependencies,
        budget,
    )
    if not resolved.accepted:
        return CandidateValidation(resolved)

    return CandidateValidation(Decision.accept(), projection.world)
