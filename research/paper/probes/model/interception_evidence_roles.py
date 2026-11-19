"""Executable role-separation model for typed interception evidence.

CallSite is the common observation surface, not proof. Proven caller sites,
checked caller sites, declared arms, selected arms and mapped provenance carry
different authorities. This model makes those authority distinctions explicit
so tests can reject accidental evidence collapse.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum


class EvidenceRole(Enum):
    PROVEN_SITE = "proven_site"
    CHECKED_SITE = "checked_site"
    DECLARED_ARM = "declared_arm"
    SELECTED_ARM = "selected_arm"
    MAPPED_DECLARED_ARM = "mapped_declared_arm"
    MAPPED_SELECTED_ARM = "mapped_selected_arm"


@dataclass(frozen=True)
class RoleFacts:
    callsite: bool
    call: bool
    arm_of: bool
    intercepted: bool
    mapped_arm_of: bool


FACTS = {
    EvidenceRole.PROVEN_SITE: RoleFacts(
        callsite=True,
        call=True,
        arm_of=False,
        intercepted=False,
        mapped_arm_of=False,
    ),
    EvidenceRole.CHECKED_SITE: RoleFacts(
        callsite=True,
        call=False,
        arm_of=False,
        intercepted=False,
        mapped_arm_of=False,
    ),
    EvidenceRole.DECLARED_ARM: RoleFacts(
        callsite=True,
        call=False,
        arm_of=True,
        intercepted=False,
        mapped_arm_of=False,
    ),
    EvidenceRole.SELECTED_ARM: RoleFacts(
        callsite=True,
        call=False,
        arm_of=True,
        intercepted=True,
        mapped_arm_of=False,
    ),
    EvidenceRole.MAPPED_DECLARED_ARM: RoleFacts(
        callsite=True,
        call=False,
        arm_of=True,
        intercepted=False,
        mapped_arm_of=True,
    ),
    EvidenceRole.MAPPED_SELECTED_ARM: RoleFacts(
        callsite=True,
        call=False,
        arm_of=True,
        intercepted=True,
        mapped_arm_of=True,
    ),
}


def facts(role: EvidenceRole) -> RoleFacts:
    return FACTS[role]


def role_facts_are_coherent(row: RoleFacts) -> bool:
    return (
        row.callsite
        and not (row.call and row.arm_of)
        and (not row.intercepted or row.arm_of)
        and (not row.mapped_arm_of or row.arm_of)
    )


def role_model_is_coherent() -> bool:
    return all(role_facts_are_coherent(row) for row in FACTS.values())


def unsafe_collapsed_facts(
    role: EvidenceRole,
) -> RoleFacts:
    """DELIBERATELY UNSAFE mutant: every evidence object proves everything."""

    _ = role
    return RoleFacts(
        callsite=True,
        call=True,
        arm_of=True,
        intercepted=True,
        mapped_arm_of=True,
    )
