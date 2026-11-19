"""Executable pack-topology model for typed Transformation.lowered.

The ratified transformation API lowers a complete exposed argument pack under
one typed LowerArguments<FA> capability.  Lowering is pointwise in type but must
preserve the *pack topology*: slot order, labels, rest lanes and the assigned
setter-RHS lane are compiler-owned structure and cannot be rewritten by user
lowering code.

This model deliberately does not require lower<T>(FA<T>) -> T to be an inverse
of FA at the value level.  It checks only the typed/topological obligations
needed by the interception calculus.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum
from typing import Callable


class SlotKind(Enum):
    POSITIONAL = "positional"
    LABELED = "labeled"
    POSITIONAL_REST = "positional_rest"
    LABELED_REST = "labeled_rest"
    COMPLETE_REST = "complete_rest"
    ASSIGNED = "assigned"


@dataclass(frozen=True)
class TypedValue:
    type_id: str
    payload: object


@dataclass(frozen=True)
class MappedSlot:
    kind: SlotKind
    source_type: str
    exposed_type: str
    value: TypedValue
    label: str | None = None


@dataclass(frozen=True)
class LoweredSlot:
    kind: SlotKind
    type_id: str
    value: TypedValue
    label: str | None = None


@dataclass(frozen=True)
class LoweringRecipe:
    """Finite FA table represented as source -> exposed type rows."""

    rows: tuple[tuple[str, str], ...]

    def __post_init__(self) -> None:
        sources = tuple(source for source, _ in self.rows)
        if len(set(sources)) != len(sources):
            raise ValueError("duplicate lowering source type")

    def exposed_for(self, source_type: str) -> str:
        matches = tuple(
            exposed for source, exposed in self.rows if source == source_type
        )
        if len(matches) != 1:
            raise KeyError(source_type)
        return matches[0]


LowerValue = Callable[[str, TypedValue], TypedValue]


def slot_topology(slot: MappedSlot | LoweredSlot) -> tuple[SlotKind, str | None]:
    return slot.kind, slot.label


def pack_topology(
    pack: tuple[MappedSlot | LoweredSlot, ...],
) -> tuple[tuple[SlotKind, str | None], ...]:
    return tuple(slot_topology(slot) for slot in pack)


def _validate_label(kind: SlotKind, label: str | None) -> None:
    labeled = kind in (SlotKind.LABELED, SlotKind.LABELED_REST)
    if labeled and (not isinstance(label, str) or not label):
        raise ValueError("labeled slot requires a nonempty label")
    if not labeled and label is not None:
        raise ValueError("unlabeled slot must not carry a label")


def lower_slot(
    recipe: LoweringRecipe,
    slot: MappedSlot,
    lower_value: LowerValue,
) -> LoweredSlot:
    """Lower one mapped slot while preserving compiler-owned topology."""

    _validate_label(slot.kind, slot.label)
    expected_exposed = recipe.exposed_for(slot.source_type)
    if slot.exposed_type != expected_exposed:
        raise ValueError("mapped slot type does not match FA(source type)")
    if slot.value.type_id != slot.exposed_type:
        raise ValueError("mapped value does not inhabit exposed slot type")

    lowered = lower_value(slot.source_type, slot.value)
    if lowered.type_id != slot.source_type:
        raise ValueError("lower<T> returned a value outside source type T")

    return LoweredSlot(
        kind=slot.kind,
        type_id=slot.source_type,
        value=lowered,
        label=slot.label,
    )


def lower_pack(
    recipe: LoweringRecipe,
    pack: tuple[MappedSlot, ...],
    lower_value: LowerValue,
) -> tuple[LoweredSlot, ...]:
    """Lower every slot left-to-right without changing the pack shape."""

    lowered = tuple(
        lower_slot(recipe, slot, lower_value)
        for slot in pack
    )
    if len(lowered) != len(pack):
        raise AssertionError("lowering changed pack cardinality")
    if pack_topology(lowered) != pack_topology(pack):
        raise AssertionError("lowering changed compiler-owned pack topology")
    return lowered


def well_typed_lowering(
    source_type: str,
    value: TypedValue,
) -> TypedValue:
    """Reference lowering used by the paper model controls."""

    return TypedValue(
        type_id=source_type,
        payload=("lowered", value.payload),
    )


def unsafe_lower_pack_reorders_rest(
    recipe: LoweringRecipe,
    pack: tuple[MappedSlot, ...],
    lower_value: LowerValue,
) -> tuple[LoweredSlot, ...]:
    """DELIBERATELY UNSAFE mutant: move rest lanes to the end."""

    lowered = tuple(lower_slot(recipe, slot, lower_value) for slot in pack)
    non_rest = tuple(
        slot
        for slot in lowered
        if slot.kind not in (
            SlotKind.POSITIONAL_REST,
            SlotKind.LABELED_REST,
            SlotKind.COMPLETE_REST,
        )
    )
    rest = tuple(
        slot
        for slot in lowered
        if slot.kind in (
            SlotKind.POSITIONAL_REST,
            SlotKind.LABELED_REST,
            SlotKind.COMPLETE_REST,
        )
    )
    return non_rest + rest


def unsafe_lower_pack_erases_labels(
    recipe: LoweringRecipe,
    pack: tuple[MappedSlot, ...],
    lower_value: LowerValue,
) -> tuple[LoweredSlot, ...]:
    """DELIBERATELY UNSAFE mutant: erase labels after lowering."""

    return tuple(
        LoweredSlot(
            kind=slot.kind,
            type_id=slot.type_id,
            value=slot.value,
            label=None,
        )
        for slot in lower_pack(recipe, pack, lower_value)
    )
