"""Small immutable finite model; this is not an executable Telos model.

Arms carry declared metadata only.  Nothing in this module typechecks or runs
method bodies, verifies artifacts, or establishes that a body returns its
declared result type.  Those are explicit external premises in the paper.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum
from itertools import product
from typing import Iterable, TypeAlias

TypeId: TypeAlias = str
Selector: TypeAlias = str
CodeId: TypeAlias = str
GenericId: TypeAlias = str | None


@dataclass(frozen=True)
class TypeGraph:
    """Finite nominal subtype DAG and its exact runtime-type subset."""

    types: tuple[TypeId, ...]
    parents: tuple[tuple[TypeId, tuple[TypeId, ...]], ...]
    runtime_types: tuple[TypeId, ...]

    def __post_init__(self) -> None:
        if not self.types or any(not type_id for type_id in self.types):
            raise ValueError("finite type universe needs nonempty identities")
        if len(set(self.types)) != len(self.types):
            raise ValueError("duplicate type identity")
        if len(set(self.runtime_types)) != len(self.runtime_types):
            raise ValueError("duplicate runtime type identity")
        if not set(self.runtime_types) <= set(self.types):
            raise ValueError("runtime type outside finite universe")
        parent_map = dict(self.parents)
        if len(parent_map) != len(self.parents):
            raise ValueError("duplicate parent-map key")
        if set(parent_map) - set(self.types):
            raise ValueError("parent map has unknown child")
        for child, ancestors in parent_map.items():
            if len(set(ancestors)) != len(ancestors):
                raise ValueError(f"duplicate parent of {child}")
            if not set(ancestors) <= set(self.types):
                raise ValueError(f"unknown parent of {child}")
        visiting: set[TypeId] = set()
        visited: set[TypeId] = set()

        def visit(node: TypeId) -> None:
            if node in visiting:
                raise ValueError("subtype relation must be acyclic")
            if node in visited:
                return
            visiting.add(node)
            for parent in parent_map.get(node, ()):
                visit(parent)
            visiting.remove(node)
            visited.add(node)

        for node in self.types:
            visit(node)

    def is_subtype(self, child: TypeId, parent: TypeId) -> bool:
        if child not in self.types or parent not in self.types:
            return False
        if child == parent:
            return True
        parents = dict(self.parents)
        pending = list(parents.get(child, ()))
        seen: set[TypeId] = set()
        while pending:
            current = pending.pop()
            if current == parent:
                return True
            if current not in seen:
                seen.add(current)
                pending.extend(parents.get(current, ()))
        return False

    def runtime_subtypes(self, bound: TypeId) -> tuple[TypeId, ...]:
        return tuple(t for t in self.runtime_types if self.is_subtype(t, bound))

    def vector_leq(self, left: tuple[TypeId, ...], right: tuple[TypeId, ...]) -> bool:
        return len(left) == len(right) and all(
            self.is_subtype(a, b) for a, b in zip(left, right)
        )


@dataclass(frozen=True)
class FunctionType:
    parameters: tuple[TypeId, ...]
    result: TypeId


def callable_subtype(graph: TypeGraph, actual: FunctionType, expected: FunctionType) -> bool:
    """Function subtyping: contravariant parameters, covariant result."""
    return (
        len(actual.parameters) == len(expected.parameters)
        and all(
            graph.is_subtype(expected_parameter, actual_parameter)
            for actual_parameter, expected_parameter in zip(
                actual.parameters, expected.parameters
            )
        )
        and graph.is_subtype(actual.result, expected.result)
    )


class Tri(Enum):
    TRUE = "true"
    FALSE = "false"
    UNKNOWN = "unknown"


@dataclass(frozen=True)
class RouteKey:
    receiver: TypeId
    selector: Selector


@dataclass(frozen=True)
class DispatchKey:
    receiver: TypeId
    selector: Selector
    arguments: tuple[TypeId, ...]
    generic: GenericId = None


@dataclass(frozen=True)
class Guard:
    """Finite condition table. Missing rows evaluate to UNKNOWN, never TRUE."""

    rows: tuple[tuple[DispatchKey, Tri], ...]

    def evaluate(self, key: DispatchKey) -> Tri:
        values = [value for row_key, value in self.rows if row_key == key]
        if len(values) > 1:
            return Tri.UNKNOWN
        return values[0] if values else Tri.UNKNOWN


@dataclass(frozen=True)
class Arm:
    arm_id: str
    parameters: tuple[TypeId, ...]
    result: TypeId
    binding_id: str
    body_digest: str
    guard: Guard | None = None


@dataclass(frozen=True)
class RouteEntry:
    key: RouteKey
    arms: tuple[Arm, ...]


class SelectionKind(Enum):
    SELECTED = "selected"
    MISS = "miss"
    AMBIGUOUS = "ambiguous"
    UNKNOWN = "unknown"


@dataclass(frozen=True)
class Selection:
    kind: SelectionKind
    arm: Arm | None = None


def _admitting_arms(
    graph: TypeGraph, entry: RouteEntry, key: DispatchKey
) -> tuple[tuple[Arm, ...], bool]:
    admitted: list[Arm] = []
    unknown = False
    for arm in entry.arms:
        if len(arm.parameters) != len(key.arguments):
            continue
        if not all(
            graph.is_subtype(actual, parameter)
            for actual, parameter in zip(key.arguments, arm.parameters)
        ):
            continue
        condition = arm.guard.evaluate(key) if arm.guard is not None else Tri.TRUE
        if condition is Tri.TRUE:
            admitted.append(arm)
        elif condition is Tri.UNKNOWN:
            unknown = True
    return tuple(admitted), unknown


def select_reference(world: DispatchWorld, key: DispatchKey) -> Selection:
    """Declarative oracle: a winner must be <= every admitted arm."""
    if key.generic not in world.generic_descriptors:
        return Selection(SelectionKind.UNKNOWN)
    entry = world.entry(key.receiver, key.selector)
    if entry is None:
        return Selection(SelectionKind.MISS)
    admitted, has_unknown = _admitting_arms(world.graph, entry, key)
    if has_unknown:
        return Selection(SelectionKind.UNKNOWN)
    if not admitted:
        return Selection(SelectionKind.MISS)
    least = tuple(
        candidate
        for candidate in admitted
        if all(
            world.graph.vector_leq(candidate.parameters, other.parameters)
            for other in admitted
        )
    )
    if len(least) == 1:
        return Selection(SelectionKind.SELECTED, least[0])
    return Selection(SelectionKind.AMBIGUOUS)


def select_minima(world: DispatchWorld, key: DispatchKey) -> Selection:
    """Pairwise algorithm: remove every arm strictly dominated by another."""
    if key.generic not in world.generic_descriptors:
        return Selection(SelectionKind.UNKNOWN)
    entry = world.entry(key.receiver, key.selector)
    if entry is None:
        return Selection(SelectionKind.MISS)
    admitted, has_unknown = _admitting_arms(world.graph, entry, key)
    if has_unknown:
        return Selection(SelectionKind.UNKNOWN)
    if not admitted:
        return Selection(SelectionKind.MISS)
    minimal = tuple(
        candidate
        for candidate in admitted
        if not any(
            other.arm_id != candidate.arm_id
            and world.graph.vector_leq(other.parameters, candidate.parameters)
            and not world.graph.vector_leq(candidate.parameters, other.parameters)
            for other in admitted
        )
    )
    if len(minimal) == 1:
        return Selection(SelectionKind.SELECTED, minimal[0])
    return Selection(SelectionKind.AMBIGUOUS)


@dataclass(frozen=True)
class DispatchWorld:
    graph: TypeGraph
    entries: tuple[RouteEntry, ...]
    generic_descriptors: tuple[GenericId, ...] = (None,)
    world_id: str = "world"

    def __post_init__(self) -> None:
        keys = [entry.key for entry in self.entries]
        if len(set(keys)) != len(keys):
            raise ValueError("duplicate exact receiver/selector entry")
        if not self.generic_descriptors or len(set(self.generic_descriptors)) != len(
            self.generic_descriptors
        ):
            raise ValueError("generic descriptor universe must be nonempty and unique")

    def entry(self, receiver: TypeId, selector: Selector) -> RouteEntry | None:
        for entry in self.entries:
            if entry.key == RouteKey(receiver, selector):
                return entry
        return None

    def route_map(self) -> dict[RouteKey, RouteEntry]:
        return {entry.key: entry for entry in self.entries}

    def changed_route_keys(self, other: DispatchWorld) -> frozenset[RouteKey]:
        before, after = self.route_map(), other.route_map()
        return frozenset(
            key for key in before.keys() | after.keys() if before.get(key) != after.get(key)
        )

    def well_formed(self) -> bool:
        if any(
            descriptor is not None and not descriptor
            for descriptor in self.generic_descriptors
        ):
            return False
        for entry in self.entries:
            if entry.key.receiver not in self.graph.types or not entry.key.selector:
                return False
            if len({arm.arm_id for arm in entry.arms}) != len(entry.arms):
                return False
            if any(not arm.arm_id or not arm.binding_id or not arm.body_digest for arm in entry.arms):
                return False
            if len({arm.parameters for arm in entry.arms}) != len(entry.arms):
                # Equivalent domains with distinct bodies have no unique least arm.
                return False
            arities = {len(arm.parameters) for arm in entry.arms}
            if len(arities) > 1:
                return False
            if any(
                arm.result not in self.graph.types
                or any(parameter not in self.graph.types for parameter in arm.parameters)
                for arm in entry.arms
            ):
                return False
            # Route result monotonicity is a world-formation law, not merely a
            # property of whichever call certificates happen to be retained.
            # Whenever one arm is at least as specific as another arm, its
            # declared result must be a subtype of the broader arm's result.
            # Equal parameter domains were rejected above, so distinct arms
            # compared here are either strictly ordered or incomparable.
            for specific in entry.arms:
                for broad in entry.arms:
                    if specific.arm_id == broad.arm_id:
                        continue
                    if self.graph.vector_leq(specific.parameters, broad.parameters):
                        if not self.graph.is_subtype(specific.result, broad.result):
                            return False
            arity = next(iter(arities), 0)
            argument_tuples: Iterable[tuple[TypeId, ...]] = product(
                self.graph.runtime_types, repeat=arity
            )
            for arguments in argument_tuples:
                for generic in self.generic_descriptors:
                    key = DispatchKey(
                        entry.key.receiver, entry.key.selector, tuple(arguments), generic
                    )
                    selected = select_minima(self, key)
                    if selected.kind in (SelectionKind.UNKNOWN, SelectionKind.AMBIGUOUS):
                        return False
        return True


@dataclass(frozen=True)
class CallCert:
    receiver_bound: TypeId
    selector: Selector
    argument_bounds: tuple[TypeId, ...]
    result_bound: TypeId
    generic_descriptor: GenericId = None
    cert_id: str = "call"

    def domain(self, graph: TypeGraph) -> tuple[DispatchKey, ...]:
        receivers = graph.runtime_subtypes(self.receiver_bound)
        arguments = tuple(
            graph.runtime_subtypes(bound) for bound in self.argument_bounds
        )
        if not receivers or any(not values for values in arguments):
            return ()
        return tuple(
            DispatchKey(receiver, self.selector, tuple(args), self.generic_descriptor)
            for receiver in receivers
            for args in product(*arguments)
        )

    def footprint(self, graph: TypeGraph) -> frozenset[RouteKey]:
        # Includes absent route entries, so later insertion invalidates the index.
        return frozenset(
            RouteKey(key.receiver, key.selector) for key in self.domain(graph)
        )


@dataclass(frozen=True)
class BindingCert:
    route: RouteKey
    arm_id: str
    binding_id: str
    body_digest: str
    cert_id: str = "direct"

    def footprint(self, graph: TypeGraph) -> frozenset[RouteKey]:
        return frozenset((self.route,))


@dataclass(frozen=True)
class SelectorAbsentCert:
    """Explicit negative-lookup dependency used to test insertion invalidation."""

    route: RouteKey
    cert_id: str = "absent-selector"

    def footprint(self, graph: TypeGraph) -> frozenset[RouteKey]:
        return frozenset((self.route,))


Dependency: TypeAlias = CallCert | BindingCert | SelectorAbsentCert


@dataclass(frozen=True)
class CheckResult:
    ok: bool
    reasons: tuple[str, ...] = ()


def check_call(world: DispatchWorld, cert: CallCert) -> CheckResult:
    reasons: list[str] = []
    if cert.generic_descriptor not in world.generic_descriptors:
        return CheckResult(False, ("UNKNOWN_GENERIC",))
    if cert.receiver_bound not in world.graph.types or cert.result_bound not in world.graph.types:
        return CheckResult(False, ("UNKNOWN_TYPE",))
    if any(bound not in world.graph.types for bound in cert.argument_bounds):
        return CheckResult(False, ("UNKNOWN_TYPE",))
    for key in cert.domain(world.graph):
        selection = select_minima(world, key)
        if selection.kind is SelectionKind.MISS:
            reasons.append("UNCOVERED_TUPLE")
        elif selection.kind is SelectionKind.AMBIGUOUS:
            reasons.append("AMBIGUOUS_LEAST")
        elif selection.kind is SelectionKind.UNKNOWN:
            reasons.append("UNKNOWN_CONDITION")
        elif selection.arm is not None and not world.graph.is_subtype(
            selection.arm.result, cert.result_bound
        ):
            reasons.append("RESULT_WIDENING")
    return CheckResult(not reasons, tuple(sorted(set(reasons))))


def check_dependency(world: DispatchWorld, dependency: Dependency) -> CheckResult:
    if isinstance(dependency, CallCert):
        return check_call(world, dependency)
    entry = world.entry(dependency.route.receiver, dependency.route.selector)
    if isinstance(dependency, SelectorAbsentCert):
        return CheckResult(entry is None, () if entry is None else ("ABSENCE_INVALIDATED",))
    if entry is None:
        return CheckResult(False, ("DIRECT_ENTRY_MISSING",))
    matches = [arm for arm in entry.arms if arm.arm_id == dependency.arm_id]
    if len(matches) != 1:
        return CheckResult(False, ("DIRECT_TARGET_MISSING_OR_DUPLICATE",))
    arm = matches[0]
    if arm.binding_id != dependency.binding_id:
        return CheckResult(False, ("DIRECT_BINDING_CHANGED",))
    if arm.body_digest != dependency.body_digest:
        return CheckResult(False, ("DIRECT_BODY_CHANGED",))
    return CheckResult(True)


def check_world(world: DispatchWorld) -> CheckResult:
    return CheckResult(world.well_formed(), () if world.well_formed() else ("WORLD_INVALID",))


def check_dependencies(
    world: DispatchWorld, dependencies: Iterable[Dependency]
) -> CheckResult:
    reasons: list[str] = []
    valid_world = check_world(world)
    reasons.extend(valid_world.reasons)
    if valid_world.ok:
        for dependency in dependencies:
            reasons.extend(check_dependency(world, dependency).reasons)
    return CheckResult(not reasons, tuple(sorted(set(reasons))))


@dataclass(frozen=True)
class CodeImage:
    code_id: CodeId
    dependencies: tuple[Dependency, ...]


@dataclass(frozen=True)
class MachineState:
    epoch: int
    current: DispatchWorld
    loaded_code: tuple[CodeImage, ...] = ()

    def all_dependencies(self) -> tuple[Dependency, ...]:
        return tuple(
            dependency
            for image in self.loaded_code
            for dependency in image.dependencies
        )


@dataclass(frozen=True)
class Transition:
    accepted: bool
    state: MachineState
    reasons: tuple[str, ...] = ()


def register_code(state: MachineState, image: CodeImage) -> Transition:
    if any(existing.code_id == image.code_id for existing in state.loaded_code):
        return Transition(False, state, ("DUPLICATE_CODE_ID",))
    checked = check_dependencies(state.current, image.dependencies)
    if not checked.ok:
        return Transition(False, state, checked.reasons)
    next_state = MachineState(
        state.epoch + 1, state.current, state.loaded_code + (image,)
    )
    return Transition(True, next_state)


def publish(state: MachineState, candidate: DispatchWorld) -> Transition:
    if candidate.graph != state.current.graph:
        return Transition(False, state, ("TYPE_UNIVERSE_CHANGED",))
    if candidate.generic_descriptors != state.current.generic_descriptors:
        return Transition(False, state, ("GENERIC_UNIVERSE_CHANGED",))
    checked = check_dependencies(candidate, state.all_dependencies())
    if not checked.ok:
        return Transition(False, state, checked.reasons)
    return Transition(True, MachineState(state.epoch + 1, candidate, state.loaded_code))


@dataclass(frozen=True)
class DependencyIndex:
    by_route: tuple[tuple[RouteKey, tuple[CodeId, ...]], ...]

    @classmethod
    def build(cls, graph: TypeGraph, images: tuple[CodeImage, ...]) -> DependencyIndex:
        index: dict[RouteKey, set[CodeId]] = {}
        for image in images:
            for dependency in image.dependencies:
                for route in dependency.footprint(graph):
                    index.setdefault(route, set()).add(image.code_id)
        return cls(
            tuple(
                (route, tuple(sorted(code_ids)))
                for route, code_ids in sorted(
                    index.items(), key=lambda item: (item[0].receiver, item[0].selector)
                )
            )
        )

    def affected_code(self, changed: frozenset[RouteKey]) -> frozenset[CodeId]:
        mapping = dict(self.by_route)
        return frozenset(
            code_id
            for route in changed
            for code_id in mapping.get(route, ())
        )


def publish_incremental(state: MachineState, candidate: DispatchWorld) -> Transition:
    """Validate changed dependency keys; world coherence remains a full check."""
    if candidate.graph != state.current.graph:
        return Transition(False, state, ("TYPE_UNIVERSE_CHANGED",))
    if candidate.generic_descriptors != state.current.generic_descriptors:
        return Transition(False, state, ("GENERIC_UNIVERSE_CHANGED",))
    world_check = check_world(candidate)
    if not world_check.ok:
        return Transition(False, state, world_check.reasons)
    changed = state.current.changed_route_keys(candidate)
    index = DependencyIndex.build(state.current.graph, state.loaded_code)
    affected = index.affected_code(changed)
    image_map = {image.code_id: image for image in state.loaded_code}
    dependencies = tuple(
        dependency
        for code_id in affected
        for dependency in image_map[code_id].dependencies
        if dependency.footprint(state.current.graph) & changed
    )
    checked = check_dependencies(candidate, dependencies)
    if not checked.ok:
        return Transition(False, state, checked.reasons)
    return Transition(True, MachineState(state.epoch + 1, candidate, state.loaded_code))

