"""Bounded proxy and Proceed semantics for paper P16.

The modeled proxy has a frozen external member shape but live target behavior:

* proxy creation in W0 emits one retained Call certificate per exposed stub;
* later publication may change the selected compatible target for that stub;
* invoking an existing stub captures the invocation-time current world; and
* adding target members later never grows an already-created proxy's shape.

Proceed retains invocation data and the Call contract, not a behavior world.
Invoking it later therefore starts a fresh live target send in the then-current
world. Single-shot is the default; multi-shot must be explicitly declared.

This is an extension model outside the current Coq core theorem. It does not
model arbitrary interceptor code, generic continuation substitution, reflection
objects, or production proxy layout.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum

from .checker import check_resolved_call_point, check_semantic_call
from .core import GenericId, Selector, TypeGraph, TypeId
from .decisions import Decision, ReasonCode
from .machine import (
    Captured,
    Configuration,
    Lease,
    Value,
)
from .retention import OwnerKind, RetentionOwner
from .semantic import (
    ExactCall,
    StructuralCallCert,
    call_within_certificate_bounds,
    encode_exact_call,
)


@dataclass(frozen=True)
class ProxyMemberSpec:
    selector: Selector
    argument_bounds: tuple[TypeId, ...]
    result_bound: TypeId
    generic: GenericId = None

    @property
    def shape_key(self) -> tuple[Selector, GenericId, int]:
        return (
            self.selector,
            self.generic,
            len(self.argument_bounds),
        )


@dataclass(frozen=True)
class ProxyMember:
    spec: ProxyMemberSpec
    cert: StructuralCallCert


@dataclass(frozen=True)
class ProxyObject:
    proxy_id: str
    target: Value
    static_receiver_bound: TypeId
    members: tuple[ProxyMember, ...]

    def member(
        self,
        selector: Selector,
        generic: GenericId,
        arity: int,
    ) -> ProxyMember | None:
        key = (selector, generic, arity)
        matches = [
            member
            for member in self.members
            if member.spec.shape_key == key
        ]
        return matches[0] if len(matches) == 1 else None

    @property
    def exposed_shape(self) -> tuple[
        tuple[Selector, GenericId, int],
        ...,
    ]:
        return tuple(member.spec.shape_key for member in self.members)


@dataclass(frozen=True)
class ProxyCreation:
    decision: Decision
    proxy: ProxyObject | None = None


@dataclass(frozen=True)
class ProxyForward:
    decision: Decision
    configuration: Configuration | None = None
    exact_call: ExactCall | None = None
    binding_id: str | None = None
    body_id: str | None = None


class ProceedPolicy(Enum):
    SINGLE_SHOT = "single-shot"
    MULTI_SHOT = "multi-shot"


@dataclass(frozen=True)
class ProceedToken:
    token_id: str
    cert: StructuralCallCert
    receiver: Value
    arguments: tuple[Value, ...]
    policy: ProceedPolicy = ProceedPolicy.SINGLE_SHOT


@dataclass(frozen=True)
class ProceedState:
    token: ProceedToken
    invocation_count: int = 0


@dataclass(frozen=True)
class ProceedInvocation:
    decision: Decision
    state: ProceedState
    configuration: Configuration | None = None
    exact_call: ExactCall | None = None
    binding_id: str | None = None
    body_id: str | None = None


def create_proxy(
    configuration: Configuration,
    *,
    proxy_id: str,
    target: Value,
    static_receiver_bound: TypeId,
    members: tuple[ProxyMemberSpec, ...],
) -> ProxyCreation:
    """Create one frozen-shape proxy and emit its live forwarding obligations."""

    graph = configuration.root.current.semantic.graph
    if static_receiver_bound not in graph.types:
        return ProxyCreation(Decision.reject(ReasonCode.UNKNOWN_TYPE))
    if not graph.is_subtype(target.type_id, static_receiver_bound):
        return ProxyCreation(
            Decision.reject(ReasonCode.ARGUMENT_DOMAIN_MISMATCH)
        )

    keys = tuple(member.shape_key for member in members)
    if len(set(keys)) != len(keys):
        return ProxyCreation(
            Decision.reject(ReasonCode.PROXY_DUPLICATE_MEMBER)
        )

    emitted: list[ProxyMember] = []
    for index, spec in enumerate(members):
        cert = StructuralCallCert.emit(
            graph,
            cert_id=f"{proxy_id}:stub:{index}",
            receiver_bound=static_receiver_bound,
            selector=spec.selector,
            argument_bounds=spec.argument_bounds,
            generic=spec.generic,
            result_bound=spec.result_bound,
        )
        checked = check_semantic_call(
            configuration.root.current.semantic,
            cert,
        )
        if not checked.accepted:
            return ProxyCreation(checked)
        emitted.append(ProxyMember(spec, cert))

    return ProxyCreation(
        Decision.accept(),
        ProxyObject(
            proxy_id=proxy_id,
            target=target,
            static_receiver_bound=static_receiver_bound,
            members=tuple(emitted),
        ),
    )


def owner_for_proxy(proxy: ProxyObject) -> RetentionOwner:
    return RetentionOwner(
        owner_id=f"proxy:{proxy.proxy_id}",
        kind=OwnerKind.PROXY,
        dependencies=tuple(
            member.cert for member in proxy.members
        ),
    )


def _begin_live_send(
    configuration: Configuration,
    *,
    cert: StructuralCallCert,
    receiver: Value,
    arguments: tuple[Value, ...],
) -> ProxyForward:
    graph = configuration.root.current.resolved.graph
    exact_call = ExactCall(
        receiver=receiver.type_id,
        selector=cert.selector,
        arguments=tuple(value.type_id for value in arguments),
        generic=cert.generic,
    )
    if not call_within_certificate_bounds(
        graph,
        exact_call,
        cert,
    ):
        return ProxyForward(
            Decision.reject(ReasonCode.ARGUMENT_DOMAIN_MISMATCH)
        )
    if exact_call not in cert.exact_domain:
        return ProxyForward(
            Decision.reject(ReasonCode.CAPTURE_NOT_CERTIFIED)
        )

    checked = check_resolved_call_point(
        configuration.root.current.resolved,
        cert,
        exact_call,
    )
    if not checked.accepted:
        return ProxyForward(checked)

    binding = configuration.root.current.resolved.resolve_exact(
        exact_call
    )
    if binding is None:
        return ProxyForward(
            Decision.reject(ReasonCode.INVOCATION_TARGET_MISSING)
        )

    lease = Lease(
        world=configuration.root.current,
        cert=cert,
        receiver=receiver,
        arguments=arguments,
        exact_call=exact_call,
        encoded_key=encode_exact_call(exact_call),
    )
    return ProxyForward(
        Decision.accept(),
        Configuration(
            root=configuration.root,
            bodies=configuration.bodies,
            control=Captured(lease),
            continuation=configuration.continuation,
            final_bound=configuration.final_bound,
        ),
        exact_call,
        binding.binding_id,
        binding.body_id,
    )


def begin_proxy_forward(
    configuration: Configuration,
    proxy: ProxyObject,
    *,
    selector: Selector,
    arguments: tuple[Value, ...] = (),
    generic: GenericId = None,
) -> ProxyForward:
    """Start one live forwarding send through an existing frozen proxy stub."""

    member = proxy.member(selector, generic, len(arguments))
    if member is None:
        return ProxyForward(
            Decision.reject(ReasonCode.PROXY_MEMBER_NOT_EXPOSED)
        )
    return _begin_live_send(
        configuration,
        cert=member.cert,
        receiver=proxy.target,
        arguments=arguments,
    )


def check_proxy_result(
    graph: TypeGraph,
    member: ProxyMember,
    value: Value,
) -> Decision:
    if value.type_id not in graph.types:
        return Decision.reject(ReasonCode.UNKNOWN_TYPE)
    if not graph.is_subtype(
        value.type_id,
        member.spec.result_bound,
    ):
        return Decision.reject(ReasonCode.PROXY_RESULT_MISMATCH)
    return Decision.accept()


def capture_proceed(
    *,
    token_id: str,
    member: ProxyMember,
    receiver: Value,
    arguments: tuple[Value, ...],
    policy: ProceedPolicy = ProceedPolicy.SINGLE_SHOT,
) -> ProceedState:
    """Retain invocation data and contract without retaining a behavior world."""

    return ProceedState(
        ProceedToken(
            token_id=token_id,
            cert=member.cert,
            receiver=receiver,
            arguments=arguments,
            policy=policy,
        )
    )


def owner_for_proceed(state: ProceedState) -> RetentionOwner:
    return RetentionOwner(
        owner_id=f"continuation:{state.token.token_id}",
        kind=OwnerKind.CONTINUATION,
        dependencies=(state.token.cert,),
    )


def invoke_proceed(
    configuration: Configuration,
    state: ProceedState,
    *,
    arguments: tuple[Value, ...] | None = None,
) -> ProceedInvocation:
    token = state.token
    if (
        token.policy is ProceedPolicy.SINGLE_SHOT
        and state.invocation_count > 0
    ):
        return ProceedInvocation(
            Decision.reject(ReasonCode.PROCEED_ALREADY_CONSUMED),
            state,
        )

    actual_arguments = (
        token.arguments if arguments is None else arguments
    )
    forwarded = _begin_live_send(
        configuration,
        cert=token.cert,
        receiver=token.receiver,
        arguments=actual_arguments,
    )
    if not forwarded.decision.accepted:
        return ProceedInvocation(
            forwarded.decision,
            state,
        )

    next_state = ProceedState(
        token=token,
        invocation_count=state.invocation_count + 1,
    )
    return ProceedInvocation(
        Decision.accept(),
        next_state,
        forwarded.configuration,
        forwarded.exact_call,
        forwarded.binding_id,
        forwarded.body_id,
    )
