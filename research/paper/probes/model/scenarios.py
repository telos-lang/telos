"""Canonical mixed-world scenario for local validation of the research model.

The fixture is data only. Importing it does not execute a history. The caller
body performs two live sends in one activation, allowing a local test to step
through the first send under W0, publish W1, and observe the second send capture
W1 without replacing the caller body.
"""

from __future__ import annotations

from dataclasses import dataclass

from .compiler import RawLet, RawSend, elaborate_body, registration_for_bodies
from .core import Arm, DispatchWorld, RouteEntry, RouteKey, TypeGraph
from .machine import (
    Body,
    CodeRegistration,
    Configuration,
    Evaluate,
    Literal,
    Local,
    Value,
    build_root,
)
from .projection import BindingMetadata


@dataclass(frozen=True)
class PaperScenario:
    initial_configuration: Configuration
    old_caller: Body
    safe_candidate: DispatchWorld
    safe_metadata: tuple[BindingMetadata, ...]
    safe_new_bodies: tuple[Body, ...]
    safe_new_registrations: tuple[CodeRegistration, ...]
    widening_candidate: DispatchWorld
    widening_metadata: tuple[BindingMetadata, ...]
    widening_new_bodies: tuple[Body, ...]
    widening_new_registrations: tuple[CodeRegistration, ...]


def paper_graph() -> TypeGraph:
    return TypeGraph(
        types=(
            "Object",
            "Animal",
            "Dog",
            "Text",
            "DogText",
            "Socket",
        ),
        parents=(
            ("Animal", ("Object",)),
            ("Dog", ("Animal",)),
            ("Text", ("Object",)),
            ("DogText", ("Text",)),
            ("Socket", ("Object",)),
        ),
        runtime_types=(
            "Animal",
            "Dog",
            "Text",
            "DogText",
            "Socket",
        ),
    )


def _old_describe_body() -> Body:
    from .machine import Return

    return Body(
        code_id="describe-old-code",
        body_id="describe-old-body",
        body_digest="describe-old-digest",
        receiver_bound="Animal",
        argument_bounds=(),
        result_bound="Text",
        expr=Return(Literal(Value("Text", "old-description"))),
        dependencies=(),
    )


def _dog_describe_body() -> Body:
    from .machine import Return

    return Body(
        code_id="describe-dog-code",
        body_id="describe-dog-body",
        body_digest="describe-dog-digest",
        receiver_bound="Dog",
        argument_bounds=(),
        result_bound="DogText",
        expr=Return(Literal(Value("DogText", "new-dog-description"))),
        dependencies=(),
    )


def _socket_describe_body() -> Body:
    from .machine import Return

    return Body(
        code_id="describe-socket-code",
        body_id="describe-socket-body",
        body_digest="describe-socket-digest",
        receiver_bound="Dog",
        argument_bounds=(),
        result_bound="Socket",
        expr=Return(Literal(Value("Socket", "incompatible"))),
        dependencies=(),
    )


def _base_world(graph: TypeGraph) -> DispatchWorld:
    old_arm = Arm(
        "describe-old-arm",
        (),
        "Text",
        "describe-old-binding",
        "describe-old-digest",
    )
    return DispatchWorld(
        graph=graph,
        entries=(
            RouteEntry(RouteKey("Animal", "describe"), (old_arm,)),
            RouteEntry(RouteKey("Dog", "describe"), (old_arm,)),
        ),
        generic_descriptors=(None,),
        world_id="W0",
    )


def _safe_world(graph: TypeGraph) -> DispatchWorld:
    old_arm = Arm(
        "describe-old-arm",
        (),
        "Text",
        "describe-old-binding",
        "describe-old-digest",
    )
    dog_arm = Arm(
        "describe-dog-arm",
        (),
        "DogText",
        "describe-dog-binding",
        "describe-dog-digest",
    )
    return DispatchWorld(
        graph=graph,
        entries=(
            RouteEntry(RouteKey("Animal", "describe"), (old_arm,)),
            RouteEntry(RouteKey("Dog", "describe"), (dog_arm,)),
        ),
        generic_descriptors=(None,),
        world_id="W1",
    )


def _widening_world(graph: TypeGraph) -> DispatchWorld:
    old_arm = Arm(
        "describe-old-arm",
        (),
        "Text",
        "describe-old-binding",
        "describe-old-digest",
    )
    bad_arm = Arm(
        "describe-socket-arm",
        (),
        "Socket",
        "describe-socket-binding",
        "describe-socket-digest",
    )
    return DispatchWorld(
        graph=graph,
        entries=(
            RouteEntry(RouteKey("Animal", "describe"), (old_arm,)),
            RouteEntry(RouteKey("Dog", "describe"), (bad_arm,)),
        ),
        generic_descriptors=(None,),
        world_id="Wbad",
    )


def build_paper_scenario() -> PaperScenario:
    graph = paper_graph()
    base = _base_world(graph)

    raw_caller = RawLet(
        RawSend("describe", None, Local(0), (), "Text"),
        RawSend("describe", None, Local(0), (), "Text"),
    )
    caller_result = elaborate_body(
        base,
        code_id="report-code",
        body_id="report-body",
        body_digest="report-unchanged-digest",
        receiver_bound="Animal",
        argument_bounds=(),
        result_bound="Text",
        raw_expr=raw_caller,
    )
    if not caller_result.decision.accepted or caller_result.body is None:
        raise ValueError(
            "paper scenario caller did not elaborate: "
            + ",".join(caller_result.decision.reasons)
        )
    caller = caller_result.body

    old_body = _old_describe_body()
    old_registration = registration_for_bodies(
        "describe-old-code",
        (old_body,),
    )
    caller_registration = registration_for_bodies(
        "report-code",
        (caller,),
    )

    old_metadata = (
        BindingMetadata(
            "describe-old-binding",
            "describe-old-body",
            "describe-old-digest",
        ),
    )
    root_result = build_root(
        base,
        old_metadata,
        (old_registration, caller_registration),
        (old_body, caller),
    )
    if not root_result.decision.accepted or root_result.root is None:
        raise ValueError(
            "paper scenario root did not validate: "
            + ",".join(root_result.decision.reasons)
        )

    initial = Configuration(
        root=root_result.root,
        bodies=(old_body, caller),
        control=Evaluate(
            caller.expr,
            (Value("Dog", "dog"),),
            caller.body_id,
        ),
        continuation=(),
        final_bound="Text",
    )

    dog_body = _dog_describe_body()
    dog_registration = registration_for_bodies(
        "describe-dog-code",
        (dog_body,),
    )
    safe_metadata = old_metadata + (
        BindingMetadata(
            "describe-dog-binding",
            "describe-dog-body",
            "describe-dog-digest",
        ),
    )

    socket_body = _socket_describe_body()
    socket_registration = registration_for_bodies(
        "describe-socket-code",
        (socket_body,),
    )
    widening_metadata = old_metadata + (
        BindingMetadata(
            "describe-socket-binding",
            "describe-socket-body",
            "describe-socket-digest",
        ),
    )

    return PaperScenario(
        initial_configuration=initial,
        old_caller=caller,
        safe_candidate=_safe_world(graph),
        safe_metadata=safe_metadata,
        safe_new_bodies=(dog_body,),
        safe_new_registrations=(dog_registration,),
        widening_candidate=_widening_world(graph),
        widening_metadata=widening_metadata,
        widening_new_bodies=(socket_body,),
        widening_new_registrations=(socket_registration,),
    )
