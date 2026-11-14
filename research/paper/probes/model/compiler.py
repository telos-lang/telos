"""Certificate-producing elaborator for the bounded research calculus.

The raw syntax is intentionally tiny. Its purpose is to close the model-level
bridge between a statically typed Send and the StructuralCallCert consumed by
the candidate checker and mixed-world machine.
"""

from __future__ import annotations

from dataclasses import dataclass

from .checker import check_semantic_call
from .core import DispatchWorld, GenericId, Selector, TypeId
from .decisions import Decision, DecisionKind, ReasonCode
from .machine import (
    Body,
    CodeRegistration,
    Expr,
    Let,
    Operand,
    Return,
    Send,
    operand_type,
)
from .semantic import StructuralCallCert


@dataclass(frozen=True)
class RawReturn:
    operand: Operand


@dataclass(frozen=True)
class RawLet:
    bound: "RawExpr"
    body: "RawExpr"


@dataclass(frozen=True)
class RawSend:
    selector: Selector
    generic: GenericId
    receiver: Operand
    arguments: tuple[Operand, ...]
    result_bound: TypeId


RawExpr = RawReturn | RawLet | RawSend


@dataclass(frozen=True)
class ElaborationResult:
    decision: Decision
    expr: Expr | None = None
    result_type: TypeId | None = None
    dependencies: tuple[StructuralCallCert, ...] = ()
    next_cert_index: int = 0


@dataclass(frozen=True)
class BodyElaborationResult:
    decision: Decision
    body: Body | None = None


def _call_failure(decision: Decision) -> Decision:
    reasons = (ReasonCode.ELABORATION_CALL_REJECTED.value,) + decision.reasons
    if decision.kind is DecisionKind.UNKNOWN:
        return Decision.unknown(*reasons)
    return Decision.reject(*reasons)


def elaborate_expr(
    world: DispatchWorld,
    gamma: tuple[TypeId, ...],
    raw: RawExpr,
    *,
    cert_prefix: str = "call",
    start_cert_index: int = 0,
) -> ElaborationResult:
    graph = world.graph
    if not world.well_formed():
        return ElaborationResult(
            Decision.reject(ReasonCode.WORLD_INVALID),
            next_cert_index=start_cert_index,
        )

    if isinstance(raw, RawReturn):
        result = operand_type(graph, gamma, raw.operand)
        if result is None:
            return ElaborationResult(
                Decision.reject(ReasonCode.ELABORATION_TYPE_ERROR),
                next_cert_index=start_cert_index,
            )
        return ElaborationResult(
            Decision.accept(),
            Return(raw.operand),
            result,
            (),
            start_cert_index,
        )

    if isinstance(raw, RawLet):
        bound = elaborate_expr(
            world,
            gamma,
            raw.bound,
            cert_prefix=cert_prefix,
            start_cert_index=start_cert_index,
        )
        if not bound.decision.accepted or bound.expr is None or bound.result_type is None:
            return bound

        body = elaborate_expr(
            world,
            gamma + (bound.result_type,),
            raw.body,
            cert_prefix=cert_prefix,
            start_cert_index=bound.next_cert_index,
        )
        if not body.decision.accepted or body.expr is None or body.result_type is None:
            return body

        return ElaborationResult(
            Decision.accept(),
            Let(bound.expr, body.expr),
            body.result_type,
            bound.dependencies + body.dependencies,
            body.next_cert_index,
        )

    receiver_type = operand_type(graph, gamma, raw.receiver)
    if receiver_type is None:
        return ElaborationResult(
            Decision.reject(ReasonCode.ELABORATION_TYPE_ERROR),
            next_cert_index=start_cert_index,
        )

    argument_types: list[TypeId] = []
    for argument in raw.arguments:
        actual = operand_type(graph, gamma, argument)
        if actual is None:
            return ElaborationResult(
                Decision.reject(ReasonCode.ELABORATION_TYPE_ERROR),
                next_cert_index=start_cert_index,
            )
        argument_types.append(actual)

    if raw.result_bound not in graph.types:
        return ElaborationResult(
            Decision.reject(ReasonCode.ELABORATION_TYPE_ERROR),
            next_cert_index=start_cert_index,
        )

    cert = StructuralCallCert.emit(
        graph,
        cert_id=f"{cert_prefix}-{start_cert_index}",
        receiver_bound=receiver_type,
        selector=raw.selector,
        argument_bounds=tuple(argument_types),
        generic=raw.generic,
        result_bound=raw.result_bound,
    )
    checked = check_semantic_call(world, cert)
    if not checked.accepted:
        return ElaborationResult(
            _call_failure(checked),
            next_cert_index=start_cert_index + 1,
        )

    return ElaborationResult(
        Decision.accept(),
        Send(cert, raw.receiver, raw.arguments),
        cert.result_bound,
        (cert,),
        start_cert_index + 1,
    )


def elaborate_body(
    world: DispatchWorld,
    *,
    code_id: str,
    body_id: str,
    body_digest: str,
    receiver_bound: TypeId,
    argument_bounds: tuple[TypeId, ...],
    result_bound: TypeId,
    raw_expr: RawExpr,
    cert_prefix: str | None = None,
) -> BodyElaborationResult:
    graph = world.graph
    if (
        receiver_bound not in graph.types
        or result_bound not in graph.types
        or any(bound not in graph.types for bound in argument_bounds)
    ):
        return BodyElaborationResult(
            Decision.reject(ReasonCode.ELABORATION_TYPE_ERROR)
        )

    result = elaborate_expr(
        world,
        (receiver_bound,) + argument_bounds,
        raw_expr,
        cert_prefix=cert_prefix or f"{body_id}-call",
    )
    if not result.decision.accepted or result.expr is None or result.result_type is None:
        return BodyElaborationResult(result.decision)

    if not graph.is_subtype(result.result_type, result_bound):
        return BodyElaborationResult(
            Decision.reject(ReasonCode.ELABORATION_TYPE_ERROR)
        )

    return BodyElaborationResult(
        Decision.accept(),
        Body(
            code_id=code_id,
            body_id=body_id,
            body_digest=body_digest,
            receiver_bound=receiver_bound,
            argument_bounds=argument_bounds,
            result_bound=result_bound,
            expr=result.expr,
            dependencies=result.dependencies,
        ),
    )


def registration_for_bodies(
    code_id: str,
    bodies: tuple[Body, ...],
) -> CodeRegistration:
    if any(body.code_id != code_id for body in bodies):
        raise ValueError("all bodies in one registration must share code_id")

    dependencies = []
    seen_dependencies = set()
    for body in bodies:
        for dependency in body.dependencies:
            if dependency not in seen_dependencies:
                seen_dependencies.add(dependency)
                dependencies.append(dependency)

    return CodeRegistration(
        code_id=code_id,
        body_ids=tuple(body.body_id for body in bodies),
        dependencies=tuple(dependencies),
    )
