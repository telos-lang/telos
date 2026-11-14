"""Changed-key locality for the structural research model.

World coherence and semantic-to-resolved projection remain global operations.
Only retained dependency revalidation is selective. This intentionally mirrors
the paper's first incremental algorithm: optimization must never turn omitted
work into acceptance.
"""

from __future__ import annotations

from dataclasses import dataclass

from .checker import (
    AbsentDependency,
    CandidateValidation,
    DirectDependency,
    FinalDependency,
    InlineDependency,
    ResearchDependency,
    check_resolved_dependency,
    check_semantic_dependency,
    collect_exact_calls,
)
from .core import DispatchWorld, RouteKey
from .decisions import (
    Decision,
    DecisionKind,
    ReasonCode,
    WorkBudget,
    combine_decisions,
)
from .projection import BindingMetadata, ProjectedWorld, project_world
from .semantic import StructuralCallCert


def dependency_footprint(
    dependency: ResearchDependency,
) -> frozenset[RouteKey]:
    if isinstance(dependency, StructuralCallCert):
        return frozenset(
            RouteKey(call.receiver, call.selector)
            for call in dependency.exact_domain
        )
    if isinstance(dependency, AbsentDependency):
        return frozenset((dependency.route,))
    if isinstance(dependency, FinalDependency):
        return frozenset(
            row.route for row in dependency.expected_shape
        )
    return frozenset(
        (
            RouteKey(
                dependency.exact_call.receiver,
                dependency.exact_call.selector,
            ),
        )
    )


@dataclass(frozen=True)
class StructuralDependencyIndex:
    by_route: tuple[tuple[RouteKey, tuple[int, ...]], ...]

    @classmethod
    def build(
        cls,
        dependencies: tuple[ResearchDependency, ...],
    ) -> "StructuralDependencyIndex":
        mapping: dict[RouteKey, set[int]] = {}
        for index, dependency in enumerate(dependencies):
            for route in dependency_footprint(dependency):
                mapping.setdefault(route, set()).add(index)
        return cls(
            tuple(
                (route, tuple(sorted(indexes)))
                for route, indexes in sorted(
                    mapping.items(),
                    key=lambda item: (
                        item[0].receiver,
                        item[0].selector,
                    ),
                )
            )
        )

    def affected(
        self,
        changed: frozenset[RouteKey],
    ) -> frozenset[int]:
        mapping = dict(self.by_route)
        return frozenset(
            index
            for route in changed
            for index in mapping.get(route, ())
        )


def validate_candidate_incremental(
    current: ProjectedWorld,
    candidate: DispatchWorld,
    metadata: tuple[BindingMetadata, ...],
    dependencies: tuple[ResearchDependency, ...],
    *,
    resolved_world_id: str | None = None,
    budget: WorkBudget | None = None,
) -> CandidateValidation:
    """Selectively recheck dependencies affected by changed route keys."""

    budget = budget if budget is not None else WorkBudget()

    if candidate.graph != current.semantic.graph:
        return CandidateValidation(
            Decision.reject(ReasonCode.TYPE_UNIVERSE_CHANGED)
        )
    if candidate.generic_descriptors != current.semantic.generic_descriptors:
        return CandidateValidation(
            Decision.reject(ReasonCode.GENERIC_UNIVERSE_CHANGED)
        )
    if not candidate.well_formed():
        return CandidateValidation(
            Decision.reject(ReasonCode.WORLD_INVALID)
        )

    changed = current.semantic.changed_route_keys(candidate)
    index = StructuralDependencyIndex.build(dependencies)
    affected_indexes = index.affected(changed)

    semantic_checks = [
        check_semantic_dependency(
            candidate,
            dependencies[dependency_index],
            budget,
        )
        for dependency_index in sorted(affected_indexes)
    ]
    semantic = combine_decisions(tuple(semantic_checks))
    if semantic.kind is not DecisionKind.ACCEPT:
        return CandidateValidation(semantic)

    projection = project_world(
        candidate,
        metadata,
        collect_exact_calls(dependencies),
        resolved_world_id=resolved_world_id,
    )
    if not projection.decision.accepted or projection.world is None:
        return CandidateValidation(projection.decision)

    # Binding/body metadata is intentionally separate from semantic route
    # structure. Direct and Inline dependencies must therefore be rechecked
    # when their projected executable binding changes even if no RouteKey
    # changed.
    executable_changes = {
        dependency_index
        for dependency_index, dependency in enumerate(dependencies)
        if isinstance(dependency, (DirectDependency, InlineDependency))
        and current.resolved.resolve_exact(dependency.exact_call)
        != projection.world.resolved.resolve_exact(dependency.exact_call)
    }
    affected_indexes = frozenset(
        set(affected_indexes) | executable_changes
    )

    resolved_checks = tuple(
        check_resolved_dependency(
            projection.world.resolved,
            dependencies[dependency_index],
            budget,
        )
        for dependency_index in sorted(affected_indexes)
    )
    resolved = combine_decisions(resolved_checks)
    if not resolved.accepted:
        return CandidateValidation(resolved)

    return CandidateValidation(Decision.accept(), projection.world)
