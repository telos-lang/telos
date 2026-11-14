"""Dependency provenance for the bounded research calculus.

The toy source language currently has one behavior-sensitive source operation:
Send. This module records one origin row per live Send and audits whether its
exact emitted StructuralCallCert survives in the owning Body dependency set.

Optimization-only Direct/Inline/Absent/Final assumptions are not inferred from
this AST; their producer provenance remains a separate modeled input.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

from dataclasses import dataclass

from .machine import Body, Expr, Let, Send
from .semantic import StructuralCallCert


@dataclass(frozen=True)
class ObligationOrigin:
    body_id: str
    expression_path: str
    operation: str
    cert_id: str
    dependency: StructuralCallCert


@dataclass(frozen=True)
class BodyProvenanceAudit:
    body_id: str
    origins: tuple[ObligationOrigin, ...]
    missing_dependencies: tuple[StructuralCallCert, ...]
    retained_dependencies_without_send_origin: tuple[object, ...]

    @property
    def complete_for_source_sends(self) -> bool:
        return not self.missing_dependencies


def extract_send_origins(body: Body) -> tuple[ObligationOrigin, ...]:
    rows: list[ObligationOrigin] = []

    def visit(expr: Expr, path: str) -> None:
        if isinstance(expr, Send):
            rows.append(
                ObligationOrigin(
                    body_id=body.body_id,
                    expression_path=path,
                    operation="send",
                    cert_id=expr.cert.cert_id,
                    dependency=expr.cert,
                )
            )
            return
        if isinstance(expr, Let):
            visit(expr.bound, path + ".bound")
            visit(expr.body, path + ".body")

    visit(body.expr, "root")
    return tuple(rows)


def audit_body_provenance(body: Body) -> BodyProvenanceAudit:
    origins = extract_send_origins(body)
    required = tuple(origin.dependency for origin in origins)

    missing = tuple(
        dependency
        for dependency in required
        if dependency not in body.dependencies
    )
    extra = tuple(
        dependency
        for dependency in body.dependencies
        if dependency not in required
    )

    return BodyProvenanceAudit(
        body_id=body.body_id,
        origins=origins,
        missing_dependencies=missing,
        retained_dependencies_without_send_origin=extra,
    )
