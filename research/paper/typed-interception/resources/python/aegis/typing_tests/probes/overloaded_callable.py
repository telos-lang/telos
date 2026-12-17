"""Investigate whether ParamSpec mapping distributes over an overloaded callable."""

from typing import assert_type

from aegis.domain import (
    Backend,
    CorrelatedPair,
    Expression,
    ExpressionArtifact,
    Job,
    ModuleArtifact,
    ModuleJob,
    Pair,
    Statement,
    StatementArtifact,
)
from aegis.mediation.callable import replicate_callable
from aegis.services import BuildService


def probe(a: BuildService, b: BuildService, e: Expression, s: Statement, job: Job) -> None:
    mapped = replicate_callable(a.build, b.build)
    assert_type(mapped(e, Backend.LOCAL), Pair[ExpressionArtifact])
    assert_type(mapped(s, Backend.LOCAL), Pair[StatementArtifact])
    assert_type(mapped(ModuleJob("export main"), Backend.LOCAL), Pair[ModuleArtifact])
    assert_type(mapped(job=e, backend=Backend.LOCAL), Pair[ExpressionArtifact])
    assert_type(mapped(job=job, backend=Backend.LOCAL), CorrelatedPair)
