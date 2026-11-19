"""Explicit-forward confused-deputy model for typed interception.

Proceed may spend the creator authority retained for the hidden target.
Explicit forward(to:) does not inherit that authority: it must be authorized by
an explicit-target grant for the target named by the source program.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum


class GrantOrigin(Enum):
    HIDDEN_CREATOR = "hidden_creator"
    EXPLICIT_TARGET = "explicit_target"


@dataclass(frozen=True)
class TargetGrant:
    target: str
    origin: GrantOrigin


def proceed_authority(
    hidden_target: str,
    grants: tuple[TargetGrant, ...],
) -> tuple[TargetGrant, ...]:
    """Authority available to ordinary Proceed on the retained hidden target."""

    return tuple(grant for grant in grants if grant.target == hidden_target)


def forward_authority(
    explicit_target: str,
    grants: tuple[TargetGrant, ...],
) -> tuple[TargetGrant, ...]:
    """Authority available to explicit forward(to:).

    A hidden-target creator grant is never promoted into forwarding authority,
    even when the explicit target happens to equal the hidden target.
    """

    return tuple(
        grant
        for grant in grants
        if grant.target == explicit_target
        and grant.origin is GrantOrigin.EXPLICIT_TARGET
    )


def can_proceed(
    hidden_target: str,
    grants: tuple[TargetGrant, ...],
) -> bool:
    return bool(proceed_authority(hidden_target, grants))


def can_forward(
    explicit_target: str,
    grants: tuple[TargetGrant, ...],
) -> bool:
    return bool(forward_authority(explicit_target, grants))



def unsafe_forward_authority_using_any_target_grant(
    explicit_target: str,
    grants: tuple[TargetGrant, ...],
) -> tuple[TargetGrant, ...]:
    """DELIBERATELY UNSAFE mutant: target equality alone grants forwarding."""

    return tuple(
        grant for grant in grants if grant.target == explicit_target
    )
