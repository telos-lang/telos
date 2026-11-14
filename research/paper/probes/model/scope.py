"""Fixed-universe scope diagnostics for paper P20.

The bounded theorem intentionally assumes an unchanged finite type universe,
subtype relation, runtime exact-type set, and generic-descriptor universe.
This module diagnoses candidate changes at that boundary. It does not implement
an open-world revalidation algorithm.
"""

from __future__ import annotations

from dataclasses import dataclass

from .core import DispatchWorld, GenericId, TypeId
from .decisions import Decision, ReasonCode


@dataclass(frozen=True)
class ParentChange:
    type_id: TypeId
    before: tuple[TypeId, ...]
    after: tuple[TypeId, ...]


@dataclass(frozen=True)
class ScopeDiff:
    added_types: tuple[TypeId, ...]
    removed_types: tuple[TypeId, ...]
    parent_changes: tuple[ParentChange, ...]
    added_runtime_types: tuple[TypeId, ...]
    removed_runtime_types: tuple[TypeId, ...]
    added_generics: tuple[GenericId, ...]
    removed_generics: tuple[GenericId, ...]
    graph_identity_changed: bool
    generic_identity_changed: bool

    @property
    def changed(self) -> bool:
        return self.graph_identity_changed or self.generic_identity_changed


def _ordered_added(before: tuple, after: tuple) -> tuple:
    before_set = set(before)
    return tuple(item for item in after if item not in before_set)


def _ordered_removed(before: tuple, after: tuple) -> tuple:
    after_set = set(after)
    return tuple(item for item in before if item not in after_set)


def compare_scope(
    current: DispatchWorld,
    candidate: DispatchWorld,
) -> ScopeDiff:
    before_graph = current.graph
    after_graph = candidate.graph

    before_parents = dict(before_graph.parents)
    after_parents = dict(after_graph.parents)
    parent_changes = tuple(
        ParentChange(
            type_id=type_id,
            before=before_parents.get(type_id, ()),
            after=after_parents.get(type_id, ()),
        )
        for type_id in sorted(
            set(before_parents) | set(after_parents)
        )
        if before_parents.get(type_id, ())
        != after_parents.get(type_id, ())
    )

    return ScopeDiff(
        added_types=_ordered_added(
            before_graph.types,
            after_graph.types,
        ),
        removed_types=_ordered_removed(
            before_graph.types,
            after_graph.types,
        ),
        parent_changes=parent_changes,
        added_runtime_types=_ordered_added(
            before_graph.runtime_types,
            after_graph.runtime_types,
        ),
        removed_runtime_types=_ordered_removed(
            before_graph.runtime_types,
            after_graph.runtime_types,
        ),
        added_generics=_ordered_added(
            current.generic_descriptors,
            candidate.generic_descriptors,
        ),
        removed_generics=_ordered_removed(
            current.generic_descriptors,
            candidate.generic_descriptors,
        ),
        graph_identity_changed=before_graph != after_graph,
        generic_identity_changed=(
            current.generic_descriptors
            != candidate.generic_descriptors
        ),
    )


def enforce_fixed_scope(
    current: DispatchWorld,
    candidate: DispatchWorld,
) -> Decision:
    """Return the same conservative scope gate used by candidate validation."""

    if candidate.graph != current.graph:
        return Decision.reject(ReasonCode.TYPE_UNIVERSE_CHANGED)
    if (
        candidate.generic_descriptors
        != current.generic_descriptors
    ):
        return Decision.reject(ReasonCode.GENERIC_UNIVERSE_CHANGED)
    return Decision.accept()


def scope_diagnostics(diff: ScopeDiff) -> tuple[str, ...]:
    messages: list[str] = []
    if diff.added_types:
        messages.append(
            "added-types:" + ",".join(diff.added_types)
        )
    if diff.removed_types:
        messages.append(
            "removed-types:" + ",".join(diff.removed_types)
        )
    for change in diff.parent_changes:
        messages.append(
            "parents:"
            + change.type_id
            + ":"
            + ",".join(change.before)
            + "->"
            + ",".join(change.after)
        )
    if diff.added_runtime_types:
        messages.append(
            "added-runtime-types:"
            + ",".join(diff.added_runtime_types)
        )
    if diff.removed_runtime_types:
        messages.append(
            "removed-runtime-types:"
            + ",".join(diff.removed_runtime_types)
        )
    if diff.added_generics:
        messages.append(
            "added-generics:"
            + ",".join(
                "<none>" if item is None else item
                for item in diff.added_generics
            )
        )
    if diff.removed_generics:
        messages.append(
            "removed-generics:"
            + ",".join(
                "<none>" if item is None else item
                for item in diff.removed_generics
            )
        )
    if diff.graph_identity_changed and not any(
        (
            diff.added_types,
            diff.removed_types,
            diff.parent_changes,
            diff.added_runtime_types,
            diff.removed_runtime_types,
        )
    ):
        messages.append("graph-identity-changed")
    if (
        diff.generic_identity_changed
        and not diff.added_generics
        and not diff.removed_generics
    ):
        messages.append("generic-order-or-identity-changed")
    return tuple(messages)
