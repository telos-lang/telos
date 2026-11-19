"""Structural promised-surface selection control for proxy interception.

Initial interception selection is bounded by the promised surface S. The hidden
target may contain additional routes or more-specific arms, but those are not
part of S and therefore cannot become the intercepted Arm merely because the
runtime receiver happens to implement them.

Proceed is a separate fresh target send. It may observe a more-specific hidden
target arm later, provided that target arm refines the retained source Arm
contract.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class TypeHierarchy:
    parents: tuple[tuple[str, str], ...]

    def is_subtype(self, child: str, parent: str) -> bool:
        if child == parent:
            return True
        mapping = dict(self.parents)
        current = child
        seen: set[str] = set()
        while current in mapping and current not in seen:
            seen.add(current)
            current = mapping[current]
            if current == parent:
                return True
        return False


@dataclass(frozen=True)
class SurfaceArm:
    arm_id: str
    selector: str
    parameter: str
    result: str


@dataclass(frozen=True)
class StructuralSurface:
    surface_id: str
    arms: tuple[SurfaceArm, ...]


@dataclass(frozen=True)
class HiddenTarget:
    target_id: str
    arms: tuple[SurfaceArm, ...]


@dataclass(frozen=True)
class Selection:
    arm: SurfaceArm | None
    reasons: tuple[str, ...] = ()


def _select(
    hierarchy: TypeHierarchy,
    arms: tuple[SurfaceArm, ...],
    *,
    selector: str,
    argument_type: str,
) -> Selection:
    admitted = tuple(
        arm
        for arm in arms
        if arm.selector == selector
        and hierarchy.is_subtype(argument_type, arm.parameter)
    )
    if not admitted:
        return Selection(None, ("MISS",))

    minimal = tuple(
        candidate
        for candidate in admitted
        if not any(
            other.arm_id != candidate.arm_id
            and hierarchy.is_subtype(
                other.parameter,
                candidate.parameter,
            )
            and not hierarchy.is_subtype(
                candidate.parameter,
                other.parameter,
            )
            for other in admitted
        )
    )
    if len(minimal) != 1:
        return Selection(None, ("AMBIGUOUS",))
    return Selection(minimal[0])


def select_intercepted_arm(
    hierarchy: TypeHierarchy,
    promised_surface: StructuralSurface,
    *,
    selector: str,
    argument_type: str,
) -> Selection:
    """Select only from the structural promised surface S."""

    return _select(
        hierarchy,
        promised_surface.arms,
        selector=selector,
        argument_type=argument_type,
    )


def proceed_select_target(
    hierarchy: TypeHierarchy,
    retained_source_arm: SurfaceArm,
    target: HiddenTarget,
    *,
    argument_type: str,
) -> Selection:
    """Fresh target selection, constrained by the retained source Arm."""

    if not hierarchy.is_subtype(
        argument_type,
        retained_source_arm.parameter,
    ):
        return Selection(None, ("PROCEED_ARGUMENT_OUTSIDE_SOURCE_ARM",))

    selected = _select(
        hierarchy,
        target.arms,
        selector=retained_source_arm.selector,
        argument_type=argument_type,
    )
    if selected.arm is None:
        return selected

    if not hierarchy.is_subtype(
        selected.arm.parameter,
        retained_source_arm.parameter,
    ):
        return Selection(None, ("PROCEED_TARGET_ARM_NOT_REFINEMENT",))

    if not hierarchy.is_subtype(
        selected.arm.result,
        retained_source_arm.result,
    ):
        return Selection(None, ("PROCEED_TARGET_RESULT_WIDENS_SOURCE_ARM",))

    return selected


def unsafe_select_initial_arm_from_hidden_target(
    hierarchy: TypeHierarchy,
    target: HiddenTarget,
    *,
    selector: str,
    argument_type: str,
) -> Selection:
    """DELIBERATELY UNSAFE mutant: initial proxy selection scans target extras."""

    return _select(
        hierarchy,
        target.arms,
        selector=selector,
        argument_type=argument_type,
    )
