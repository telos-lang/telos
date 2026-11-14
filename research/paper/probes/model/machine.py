"""Executable mixed-world machine for the bounded research calculus.

This is a Python counterpart to the current Coq operational outline. It is not
Telos bytecode and it does not model the production VM. The important semantic
boundary is preserved: Send evaluates its operands, captures one immutable
ProjectedWorld, and invocation later resolves only through that captured world.
A later Send in the same activation captures the then-current world.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum
from typing import TypeAlias

from .checker import (
    CandidateValidation,
    ResearchDependency,
    check_resolved_call_point,
    validate_candidate,
)
from .core import DispatchWorld, TypeGraph, TypeId
from .decisions import Decision, DecisionKind, ReasonCode, WorkBudget
from .projection import BindingMetadata, ProjectedWorld, ResolvedBinding
from .semantic import (
    ExactCall,
    StructuralCallCert,
    call_within_certificate_bounds,
    encode_exact_call,
)


@dataclass(frozen=True)
class Value:
    type_id: TypeId
    payload: object | None = None


@dataclass(frozen=True)
class Literal:
    value: Value


@dataclass(frozen=True)
class Local:
    index: int


Operand: TypeAlias = Literal | Local


@dataclass(frozen=True)
class Return:
    operand: Operand


@dataclass(frozen=True)
class Let:
    bound: "Expr"
    body: "Expr"


@dataclass(frozen=True)
class Send:
    cert: StructuralCallCert
    receiver: Operand
    arguments: tuple[Operand, ...]


Expr: TypeAlias = Return | Let | Send


@dataclass(frozen=True)
class Body:
    code_id: str
    body_id: str
    body_digest: str
    receiver_bound: TypeId
    argument_bounds: tuple[TypeId, ...]
    result_bound: TypeId
    expr: Expr
    dependencies: tuple[ResearchDependency, ...]


@dataclass(frozen=True)
class CodeRegistration:
    code_id: str
    body_ids: tuple[str, ...]
    dependencies: tuple[ResearchDependency, ...]


@dataclass(frozen=True)
class PublishedRoot:
    epoch: int
    current: ProjectedWorld
    registry: tuple[CodeRegistration, ...]

    def all_dependencies(self) -> tuple[ResearchDependency, ...]:
        return tuple(
            dependency
            for registration in self.registry
            for dependency in registration.dependencies
        )


@dataclass(frozen=True)
class Lease:
    world: ProjectedWorld
    cert: StructuralCallCert
    receiver: Value
    arguments: tuple[Value, ...]
    exact_call: ExactCall
    encoded_key: str


@dataclass(frozen=True)
class ResumeLet:
    body: Expr
    environment: tuple[Value, ...]
    owner_body_id: str | None


@dataclass(frozen=True)
class ReturnBound:
    bound: TypeId


ContinuationFrame: TypeAlias = ResumeLet | ReturnBound


@dataclass(frozen=True)
class Evaluate:
    expr: Expr
    environment: tuple[Value, ...]
    owner_body_id: str | None = None


@dataclass(frozen=True)
class Returned:
    value: Value


@dataclass(frozen=True)
class Captured:
    lease: Lease


Control: TypeAlias = Evaluate | Returned | Captured


@dataclass(frozen=True)
class Configuration:
    root: PublishedRoot
    bodies: tuple[Body, ...]
    control: Control
    continuation: tuple[ContinuationFrame, ...]
    final_bound: TypeId


class StepKind(Enum):
    STEPPED = "stepped"
    TERMINAL = "terminal"
    STUCK = "stuck"


@dataclass(frozen=True)
class ProgramStepResult:
    kind: StepKind
    configuration: Configuration
    label: str
    reasons: tuple[str, ...] = ()


@dataclass(frozen=True)
class PublicationResult:
    decision: Decision
    configuration: Configuration


@dataclass(frozen=True)
class RootBuildResult:
    decision: Decision
    root: PublishedRoot | None = None


def eval_operand(
    environment: tuple[Value, ...],
    operand: Operand,
) -> Value | None:
    if isinstance(operand, Literal):
        return operand.value
    if operand.index < 0 or operand.index >= len(environment):
        return None
    return environment[operand.index]


def operand_type(
    graph: TypeGraph,
    gamma: tuple[TypeId, ...],
    operand: Operand,
) -> TypeId | None:
    if isinstance(operand, Literal):
        return operand.value.type_id if operand.value.type_id in graph.types else None
    if operand.index < 0 or operand.index >= len(gamma):
        return None
    return gamma[operand.index]


def infer_expr_type(
    graph: TypeGraph,
    gamma: tuple[TypeId, ...],
    expr: Expr,
    dependencies: tuple[ResearchDependency, ...],
) -> TypeId | None:
    if isinstance(expr, Return):
        return operand_type(graph, gamma, expr.operand)

    if isinstance(expr, Let):
        bound = infer_expr_type(graph, gamma, expr.bound, dependencies)
        if bound is None:
            return None
        return infer_expr_type(
            graph,
            gamma + (bound,),
            expr.body,
            dependencies,
        )

    if expr.cert not in dependencies:
        return None
    if expr.cert.formation_errors(graph):
        return None

    receiver_type = operand_type(graph, gamma, expr.receiver)
    if receiver_type is None:
        return None
    if not graph.is_subtype(receiver_type, expr.cert.receiver_bound):
        return None

    argument_types: list[TypeId] = []
    for operand in expr.arguments:
        actual = operand_type(graph, gamma, operand)
        if actual is None:
            return None
        argument_types.append(actual)
    if len(argument_types) != len(expr.cert.argument_bounds):
        return None
    if any(
        not graph.is_subtype(actual, bound)
        for actual, bound in zip(argument_types, expr.cert.argument_bounds)
    ):
        return None
    return expr.cert.result_bound


def check_body(graph: TypeGraph, body: Body) -> Decision:
    known_bounds = (
        body.receiver_bound in graph.types
        and body.result_bound in graph.types
        and all(bound in graph.types for bound in body.argument_bounds)
    )
    if not known_bounds:
        return Decision.reject(ReasonCode.BODY_NOT_TYPED)
    gamma = (body.receiver_bound,) + body.argument_bounds
    inferred = infer_expr_type(graph, gamma, body.expr, body.dependencies)
    if inferred is None or not graph.is_subtype(inferred, body.result_bound):
        return Decision.reject(ReasonCode.BODY_NOT_TYPED)
    return Decision.accept()


def _body_map(bodies: tuple[Body, ...]) -> dict[str, Body] | None:
    result: dict[str, Body] = {}
    for body in bodies:
        if body.body_id in result:
            return None
        result[body.body_id] = body
    return result


def binding_body_linked(
    graph: TypeGraph,
    binding: ResolvedBinding,
    body: Body,
) -> bool:
    return (
        binding.body_id == body.body_id
        and binding.body_digest == body.body_digest
        and graph.is_subtype(binding.receiver_bound, body.receiver_bound)
        and graph.vector_leq(binding.argument_bounds, body.argument_bounds)
        and graph.is_subtype(body.result_bound, binding.result)
    )


def check_world_link(
    world: ProjectedWorld,
    bodies: tuple[Body, ...],
) -> Decision:
    body_map = _body_map(bodies)
    if body_map is None:
        return Decision.reject(ReasonCode.DUPLICATE_BODY_ID)
    for row in world.resolved.rows:
        body = body_map.get(row.binding.body_id)
        if body is None:
            return Decision.reject(ReasonCode.BODY_NOT_FOUND)
        if not binding_body_linked(world.resolved.graph, row.binding, body):
            return Decision.reject(ReasonCode.BODY_LINK_MISMATCH)
        body_check = check_body(world.resolved.graph, body)
        if not body_check.accepted:
            return body_check
    return Decision.accept()


def check_registry_code_agreement(
    registrations: tuple[CodeRegistration, ...],
    bodies: tuple[Body, ...],
) -> Decision:
    body_map = _body_map(bodies)
    if body_map is None:
        return Decision.reject(ReasonCode.DUPLICATE_BODY_ID)
    code_ids: set[str] = set()
    registered_body_ids: set[str] = set()
    for registration in registrations:
        if registration.code_id in code_ids:
            return Decision.reject(ReasonCode.DUPLICATE_CODE_ID)
        code_ids.add(registration.code_id)
        for body_id in registration.body_ids:
            if body_id in registered_body_ids:
                return Decision.reject(ReasonCode.DUPLICATE_BODY_ID)
            registered_body_ids.add(body_id)
            body = body_map.get(body_id)
            if body is None or body.code_id != registration.code_id:
                return Decision.reject(ReasonCode.BODY_NOT_FOUND)
            if any(
                dependency not in registration.dependencies
                for dependency in body.dependencies
            ):
                return Decision.reject(ReasonCode.DEPENDENCY_NOT_REGISTERED)
    if set(body_map) != registered_body_ids:
        return Decision.reject(ReasonCode.BODY_NOT_FOUND)
    return Decision.accept()


def build_root(
    semantic_world: DispatchWorld,
    metadata: tuple[BindingMetadata, ...],
    registrations: tuple[CodeRegistration, ...],
    bodies: tuple[Body, ...],
    *,
    epoch: int = 0,
    budget: WorkBudget | None = None,
) -> RootBuildResult:
    agreement = check_registry_code_agreement(registrations, bodies)
    if not agreement.accepted:
        return RootBuildResult(agreement)

    dependencies = tuple(
        dependency
        for registration in registrations
        for dependency in registration.dependencies
    )
    validated = validate_candidate(
        semantic_world,
        metadata,
        dependencies,
        current=None,
        resolved_world_id=semantic_world.world_id,
        budget=budget,
    )
    if not validated.decision.accepted or validated.world is None:
        return RootBuildResult(validated.decision)

    linked = check_world_link(validated.world, bodies)
    if not linked.accepted:
        return RootBuildResult(linked)

    return RootBuildResult(
        Decision.accept(),
        PublishedRoot(epoch, validated.world, registrations),
    )


def is_terminal(configuration: Configuration) -> bool:
    return (
        isinstance(configuration.control, Returned)
        and not configuration.continuation
    )


def terminal_result_within_bound(configuration: Configuration) -> bool:
    if not is_terminal(configuration):
        return False
    assert isinstance(configuration.control, Returned)
    return configuration.root.current.resolved.graph.is_subtype(
        configuration.control.value.type_id,
        configuration.final_bound,
    )


def _stuck(
    configuration: Configuration,
    label: str,
    *reasons: str | ReasonCode,
) -> ProgramStepResult:
    values = tuple(
        reason.value if isinstance(reason, ReasonCode) else reason
        for reason in reasons
    )
    return ProgramStepResult(
        StepKind.STUCK,
        configuration,
        label,
        tuple(sorted(set(values))),
    )


def _stepped(
    configuration: Configuration,
    *,
    control: Control,
    continuation: tuple[ContinuationFrame, ...] | None = None,
    label: str,
) -> ProgramStepResult:
    return ProgramStepResult(
        StepKind.STEPPED,
        Configuration(
            root=configuration.root,
            bodies=configuration.bodies,
            control=control,
            continuation=(
                configuration.continuation
                if continuation is None
                else continuation
            ),
            final_bound=configuration.final_bound,
        ),
        label,
    )


def program_step(
    configuration: Configuration,
    budget: WorkBudget | None = None,
) -> ProgramStepResult:
    if is_terminal(configuration):
        return ProgramStepResult(
            StepKind.TERMINAL,
            configuration,
            "terminal",
        )

    graph = configuration.root.current.resolved.graph
    control = configuration.control

    if isinstance(control, Evaluate):
        expr = control.expr
        if isinstance(expr, Return):
            value = eval_operand(control.environment, expr.operand)
            if value is None:
                return _stuck(
                    configuration,
                    "return",
                    ReasonCode.OPERAND_NOT_AVAILABLE,
                )
            return _stepped(
                configuration,
                control=Returned(value),
                label="return",
            )

        if isinstance(expr, Let):
            frame = ResumeLet(
                expr.body,
                control.environment,
                control.owner_body_id,
            )
            return _stepped(
                configuration,
                control=Evaluate(
                    expr.bound,
                    control.environment,
                    control.owner_body_id,
                ),
                continuation=(frame,) + configuration.continuation,
                label="let",
            )

        receiver = eval_operand(control.environment, expr.receiver)
        if receiver is None:
            return _stuck(
                configuration,
                "capture",
                ReasonCode.OPERAND_NOT_AVAILABLE,
            )
        arguments: list[Value] = []
        for operand in expr.arguments:
            value = eval_operand(control.environment, operand)
            if value is None:
                return _stuck(
                    configuration,
                    "capture",
                    ReasonCode.OPERAND_NOT_AVAILABLE,
                )
            arguments.append(value)

        exact_call = ExactCall(
            receiver=receiver.type_id,
            selector=expr.cert.selector,
            arguments=tuple(value.type_id for value in arguments),
            generic=expr.cert.generic,
        )
        encoded_key = encode_exact_call(exact_call)

        if expr.cert not in configuration.root.all_dependencies():
            return _stuck(
                configuration,
                "capture",
                ReasonCode.DEPENDENCY_NOT_REGISTERED,
            )
        if expr.cert.formation_errors(graph):
            return _stuck(
                configuration,
                "capture",
                ReasonCode.CAPTURE_NOT_CERTIFIED,
            )
        if not call_within_certificate_bounds(graph, exact_call, expr.cert):
            return _stuck(
                configuration,
                "capture",
                ReasonCode.CAPTURE_NOT_CERTIFIED,
            )
        if (
            exact_call not in expr.cert.exact_domain
            or encoded_key not in expr.cert.encoded_domain
        ):
            return _stuck(
                configuration,
                "capture",
                ReasonCode.CAPTURE_NOT_CERTIFIED,
            )

        certified = check_resolved_call_point(
            configuration.root.current.resolved,
            expr.cert,
            exact_call,
            budget,
        )
        if not certified.accepted:
            return _stuck(
                configuration,
                "capture",
                ReasonCode.CAPTURE_WORLD_REJECTED,
                *certified.reasons,
            )

        lease = Lease(
            world=configuration.root.current,
            cert=expr.cert,
            receiver=receiver,
            arguments=tuple(arguments),
            exact_call=exact_call,
            encoded_key=encoded_key,
        )
        return _stepped(
            configuration,
            control=Captured(lease),
            label="capture",
        )

    if isinstance(control, Returned):
        if not configuration.continuation:
            return ProgramStepResult(
                StepKind.TERMINAL,
                configuration,
                "terminal",
            )
        frame = configuration.continuation[0]
        tail = configuration.continuation[1:]
        if isinstance(frame, ResumeLet):
            return _stepped(
                configuration,
                control=Evaluate(
                    frame.body,
                    frame.environment + (control.value,),
                    frame.owner_body_id,
                ),
                continuation=tail,
                label="resume-let",
            )

        # The formal machine does not add a dynamic result check here. The
        # ReturnBound frame is consumed structurally; preservation must derive
        # the bound from body typing, binding linkage, and the Call certificate.
        return _stepped(
            configuration,
            control=Returned(control.value),
            continuation=tail,
            label="return-to-caller",
        )

    lease = control.lease
    binding = lease.world.resolved.resolve_exact(lease.exact_call)
    if binding is None:
        return _stuck(
            configuration,
            "invoke",
            ReasonCode.INVOCATION_TARGET_MISSING,
        )

    body_map = _body_map(configuration.bodies)
    if body_map is None:
        return _stuck(
            configuration,
            "invoke",
            ReasonCode.DUPLICATE_BODY_ID,
        )
    body = body_map.get(binding.body_id)
    if body is None:
        return _stuck(
            configuration,
            "invoke",
            ReasonCode.INVOCATION_BODY_MISSING,
        )
    if not binding_body_linked(
        lease.world.resolved.graph,
        binding,
        body,
    ):
        return _stuck(
            configuration,
            "invoke",
            ReasonCode.BODY_LINK_MISMATCH,
        )
    if not check_body(lease.world.resolved.graph, body).accepted:
        return _stuck(
            configuration,
            "invoke",
            ReasonCode.BODY_NOT_TYPED,
        )
    if any(
        dependency not in configuration.root.all_dependencies()
        for dependency in body.dependencies
    ):
        return _stuck(
            configuration,
            "invoke",
            ReasonCode.DEPENDENCY_NOT_REGISTERED,
        )
    if not graph.is_subtype(
        lease.receiver.type_id,
        body.receiver_bound,
    ):
        return _stuck(
            configuration,
            "invoke",
            ReasonCode.ARGUMENT_DOMAIN_MISMATCH,
        )
    if len(lease.arguments) != len(body.argument_bounds):
        return _stuck(
            configuration,
            "invoke",
            ReasonCode.ARGUMENT_DOMAIN_MISMATCH,
        )
    if any(
        not graph.is_subtype(value.type_id, bound)
        for value, bound in zip(lease.arguments, body.argument_bounds)
    ):
        return _stuck(
            configuration,
            "invoke",
            ReasonCode.ARGUMENT_DOMAIN_MISMATCH,
        )

    frame = ReturnBound(lease.cert.result_bound)
    environment = (lease.receiver,) + lease.arguments
    return _stepped(
        configuration,
        control=Evaluate(body.expr, environment, body.body_id),
        continuation=(frame,) + configuration.continuation,
        label="invoke",
    )


def publication_step(
    configuration: Configuration,
    candidate_world: DispatchWorld,
    metadata: tuple[BindingMetadata, ...],
    *,
    new_bodies: tuple[Body, ...] = (),
    new_registrations: tuple[CodeRegistration, ...] = (),
    budget: WorkBudget | None = None,
) -> PublicationResult:
    """Atomically extend code/registry and replace the current world on success."""

    bodies = configuration.bodies + new_bodies
    registry = configuration.root.registry + new_registrations

    agreement = check_registry_code_agreement(registry, bodies)
    if not agreement.accepted:
        return PublicationResult(agreement, configuration)

    dependencies = tuple(
        dependency
        for registration in registry
        for dependency in registration.dependencies
    )
    validated: CandidateValidation = validate_candidate(
        candidate_world,
        metadata,
        dependencies,
        current=configuration.root.current,
        resolved_world_id=candidate_world.world_id,
        budget=budget,
    )
    if not validated.decision.accepted or validated.world is None:
        return PublicationResult(validated.decision, configuration)

    linked = check_world_link(validated.world, bodies)
    if not linked.accepted:
        return PublicationResult(linked, configuration)

    for body in bodies:
        checked = check_body(candidate_world.graph, body)
        if not checked.accepted:
            return PublicationResult(checked, configuration)

    next_root = PublishedRoot(
        epoch=configuration.root.epoch + 1,
        current=validated.world,
        registry=registry,
    )
    return PublicationResult(
        Decision.accept(),
        Configuration(
            root=next_root,
            bodies=bodies,
            control=configuration.control,
            continuation=configuration.continuation,
            final_bound=configuration.final_bound,
        ),
    )
