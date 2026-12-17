"""Disjoint requests and results shared by every mediation baseline.

The frozen records are synthetic data, not real compiler artifacts. Finality is
a static typing convention; Python does not seal the runtime classes.
"""

from dataclasses import dataclass
from enum import Enum
from typing import final


class Backend(Enum):
    """Simulated execution location; neither value performs network I/O."""

    LOCAL = "LOCAL"
    REMOTE = "REMOTE"


@final
@dataclass(frozen=True, slots=True)
class Expression:
    """Expression compilation request."""

    source: str


@final
@dataclass(frozen=True, slots=True)
class Statement:
    """Statement compilation request."""

    source: str


@final
@dataclass(frozen=True, slots=True)
class ModuleJob:
    """Module compilation request."""

    source: str


type Job = Expression | Statement | ModuleJob


@final
@dataclass(frozen=True, slots=True)
class ExpressionArtifact:
    """Expression-specific output and producer identity."""

    worker: str
    source: str


@final
@dataclass(frozen=True, slots=True)
class StatementArtifact:
    """Statement-specific output and producer identity."""

    worker: str
    source: str


@final
@dataclass(frozen=True, slots=True)
class ModuleArtifact:
    """Module-specific output and producer identity."""

    worker: str
    source: str


type Artifact = ExpressionArtifact | StatementArtifact | ModuleArtifact


@dataclass(frozen=True, slots=True)
class Pair[T]:
    """Two values sharing a declared component type, not necessarily a runtime class."""

    first: T
    second: T


type CorrelatedPair = Pair[ExpressionArtifact] | Pair[StatementArtifact] | Pair[ModuleArtifact]


@dataclass(frozen=True, slots=True)
class Key[T: Artifact]:
    """Synthetic typed retrieval key carrying its own value as runtime evidence."""

    value: T
