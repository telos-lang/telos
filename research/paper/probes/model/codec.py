"""Canonical JSON vectors for structural-model differential evidence.

The codec is intentionally research-specific. It serializes only immutable
semantic worlds, binding metadata, and retained research dependencies. Machine
payload values and production Telos artifacts are outside this schema.
"""

from __future__ import annotations

from dataclasses import dataclass
import json
from typing import Any

from .checker import (
    AbsentDependency,
    DirectDependency,
    FinalArmShape,
    FinalDependency,
    FinalRouteShape,
    InlineDependency,
    ResearchDependency,
)
from .core import (
    Arm,
    DispatchKey,
    DispatchWorld,
    Guard,
    RouteEntry,
    RouteKey,
    Tri,
    TypeGraph,
)
from .projection import BindingMetadata
from .semantic import ExactCall, StructuralCallCert


SCHEMA = "behavior-world-reference-vector"
SCHEMA_VERSION = 1


@dataclass(frozen=True)
class ModelVector:
    world: DispatchWorld
    metadata: tuple[BindingMetadata, ...]
    dependencies: tuple[ResearchDependency, ...]


def _exact_call_to_obj(call: ExactCall) -> dict[str, Any]:
    return {
        "receiver": call.receiver,
        "selector": call.selector,
        "arguments": list(call.arguments),
        "generic": call.generic,
    }


def _exact_call_from_obj(obj: dict[str, Any]) -> ExactCall:
    return ExactCall(
        receiver=str(obj["receiver"]),
        selector=str(obj["selector"]),
        arguments=tuple(str(item) for item in obj["arguments"]),
        generic=None if obj.get("generic") is None else str(obj["generic"]),
    )


def _dispatch_key_to_obj(key: DispatchKey) -> dict[str, Any]:
    return {
        "receiver": key.receiver,
        "selector": key.selector,
        "arguments": list(key.arguments),
        "generic": key.generic,
    }


def _dispatch_key_from_obj(obj: dict[str, Any]) -> DispatchKey:
    return DispatchKey(
        receiver=str(obj["receiver"]),
        selector=str(obj["selector"]),
        arguments=tuple(str(item) for item in obj["arguments"]),
        generic=None if obj.get("generic") is None else str(obj["generic"]),
    )


def _guard_to_obj(guard: Guard | None) -> list[dict[str, Any]] | None:
    if guard is None:
        return None
    return [
        {
            "key": _dispatch_key_to_obj(key),
            "value": value.value,
        }
        for key, value in guard.rows
    ]


def _guard_from_obj(obj: list[dict[str, Any]] | None) -> Guard | None:
    if obj is None:
        return None
    return Guard(
        tuple(
            (
                _dispatch_key_from_obj(row["key"]),
                Tri(str(row["value"])),
            )
            for row in obj
        )
    )


def _final_arm_shape_to_obj(shape: FinalArmShape) -> dict[str, Any]:
    return {
        "arm_id": shape.arm_id,
        "parameters": list(shape.parameters),
        "result": shape.result,
        "guard": _guard_to_obj(shape.guard),
    }


def _final_arm_shape_from_obj(obj: dict[str, Any]) -> FinalArmShape:
    return FinalArmShape(
        arm_id=str(obj["arm_id"]),
        parameters=tuple(str(item) for item in obj["parameters"]),
        result=str(obj["result"]),
        guard=_guard_from_obj(obj.get("guard")),
    )


def _final_route_shape_to_obj(shape: FinalRouteShape) -> dict[str, Any]:
    return {
        "receiver": shape.route.receiver,
        "selector": shape.route.selector,
        "arms": [
            _final_arm_shape_to_obj(arm)
            for arm in shape.arms
        ],
    }


def _final_route_shape_from_obj(obj: dict[str, Any]) -> FinalRouteShape:
    return FinalRouteShape(
        route=RouteKey(
            str(obj["receiver"]),
            str(obj["selector"]),
        ),
        arms=tuple(
            _final_arm_shape_from_obj(arm)
            for arm in obj["arms"]
        ),
    )


def _graph_to_obj(graph: TypeGraph) -> dict[str, Any]:
    return {
        "types": list(graph.types),
        "parents": [
            {"child": child, "parents": list(parents)}
            for child, parents in graph.parents
        ],
        "runtime_types": list(graph.runtime_types),
    }


def _graph_from_obj(obj: dict[str, Any]) -> TypeGraph:
    return TypeGraph(
        types=tuple(str(item) for item in obj["types"]),
        parents=tuple(
            (
                str(row["child"]),
                tuple(str(item) for item in row["parents"]),
            )
            for row in obj["parents"]
        ),
        runtime_types=tuple(str(item) for item in obj["runtime_types"]),
    )


def _arm_to_obj(arm: Arm) -> dict[str, Any]:
    return {
        "arm_id": arm.arm_id,
        "parameters": list(arm.parameters),
        "result": arm.result,
        "binding_id": arm.binding_id,
        "body_digest": arm.body_digest,
        "guard": _guard_to_obj(arm.guard),
    }


def _arm_from_obj(obj: dict[str, Any]) -> Arm:
    return Arm(
        arm_id=str(obj["arm_id"]),
        parameters=tuple(str(item) for item in obj["parameters"]),
        result=str(obj["result"]),
        binding_id=str(obj["binding_id"]),
        body_digest=str(obj["body_digest"]),
        guard=_guard_from_obj(obj.get("guard")),
    )


def _world_to_obj(world: DispatchWorld) -> dict[str, Any]:
    return {
        "graph": _graph_to_obj(world.graph),
        "entries": [
            {
                "receiver": entry.key.receiver,
                "selector": entry.key.selector,
                "arms": [_arm_to_obj(arm) for arm in entry.arms],
            }
            for entry in world.entries
        ],
        "generic_descriptors": list(world.generic_descriptors),
        "world_id": world.world_id,
    }


def _world_from_obj(obj: dict[str, Any]) -> DispatchWorld:
    graph = _graph_from_obj(obj["graph"])
    return DispatchWorld(
        graph=graph,
        entries=tuple(
            RouteEntry(
                RouteKey(str(row["receiver"]), str(row["selector"])),
                tuple(_arm_from_obj(arm) for arm in row["arms"]),
            )
            for row in obj["entries"]
        ),
        generic_descriptors=tuple(
            None if item is None else str(item)
            for item in obj["generic_descriptors"]
        ),
        world_id=str(obj["world_id"]),
    )


def _metadata_to_obj(metadata: BindingMetadata) -> dict[str, Any]:
    return {
        "binding_id": metadata.binding_id,
        "body_id": metadata.body_id,
        "body_digest": metadata.body_digest,
        "inline_digest": metadata.inline_digest,
    }


def _metadata_from_obj(obj: dict[str, Any]) -> BindingMetadata:
    return BindingMetadata(
        binding_id=str(obj["binding_id"]),
        body_id=str(obj["body_id"]),
        body_digest=str(obj["body_digest"]),
        inline_digest=(
            None
            if obj.get("inline_digest") is None
            else str(obj["inline_digest"])
        ),
    )


def _dependency_to_obj(dependency: ResearchDependency) -> dict[str, Any]:
    if isinstance(dependency, StructuralCallCert):
        return {
            "kind": "call",
            "cert_id": dependency.cert_id,
            "receiver_bound": dependency.receiver_bound,
            "selector": dependency.selector,
            "argument_bounds": list(dependency.argument_bounds),
            "generic": dependency.generic,
            "result_bound": dependency.result_bound,
            "exact_domain": [
                _exact_call_to_obj(call) for call in dependency.exact_domain
            ],
            "encoded_domain": list(dependency.encoded_domain),
        }
    if isinstance(dependency, DirectDependency):
        return {
            "kind": "direct",
            "cert_id": dependency.cert_id,
            "exact_call": _exact_call_to_obj(dependency.exact_call),
            "binding_id": dependency.binding_id,
            "body_id": dependency.body_id,
            "body_digest": dependency.body_digest,
            "inline_digest": dependency.inline_digest,
        }
    if isinstance(dependency, InlineDependency):
        return {
            "kind": "inline",
            "cert_id": dependency.cert_id,
            "exact_call": _exact_call_to_obj(dependency.exact_call),
            "binding_id": dependency.binding_id,
            "body_id": dependency.body_id,
            "body_digest": dependency.body_digest,
            "inline_digest": dependency.inline_digest,
        }
    if isinstance(dependency, AbsentDependency):
        return {
            "kind": "absent",
            "cert_id": dependency.cert_id,
            "receiver": dependency.route.receiver,
            "selector": dependency.route.selector,
        }
    return {
        "kind": "final",
        "cert_id": dependency.cert_id,
        "receiver_bound": dependency.receiver_bound,
        "selector": dependency.selector,
        "expected_shape": [
            _final_route_shape_to_obj(shape)
            for shape in dependency.expected_shape
        ],
    }


def _dependency_from_obj(obj: dict[str, Any]) -> ResearchDependency:
    kind = obj.get("kind")
    if kind == "call":
        return StructuralCallCert(
            cert_id=str(obj["cert_id"]),
            receiver_bound=str(obj["receiver_bound"]),
            selector=str(obj["selector"]),
            argument_bounds=tuple(
                str(item) for item in obj["argument_bounds"]
            ),
            generic=(
                None if obj.get("generic") is None else str(obj["generic"])
            ),
            result_bound=str(obj["result_bound"]),
            exact_domain=tuple(
                _exact_call_from_obj(call) for call in obj["exact_domain"]
            ),
            encoded_domain=tuple(str(item) for item in obj["encoded_domain"]),
        )
    if kind == "direct":
        return DirectDependency(
            cert_id=str(obj["cert_id"]),
            exact_call=_exact_call_from_obj(obj["exact_call"]),
            binding_id=str(obj["binding_id"]),
            body_id=str(obj["body_id"]),
            body_digest=str(obj["body_digest"]),
            inline_digest=(
                None
                if obj.get("inline_digest") is None
                else str(obj["inline_digest"])
            ),
        )
    if kind == "inline":
        return InlineDependency(
            cert_id=str(obj["cert_id"]),
            exact_call=_exact_call_from_obj(obj["exact_call"]),
            binding_id=str(obj["binding_id"]),
            body_id=str(obj["body_id"]),
            body_digest=str(obj["body_digest"]),
            inline_digest=str(obj["inline_digest"]),
        )
    if kind == "absent":
        return AbsentDependency(
            cert_id=str(obj["cert_id"]),
            route=RouteKey(
                str(obj["receiver"]),
                str(obj["selector"]),
            ),
        )
    if kind == "final":
        return FinalDependency(
            cert_id=str(obj["cert_id"]),
            receiver_bound=str(obj["receiver_bound"]),
            selector=str(obj["selector"]),
            expected_shape=tuple(
                _final_route_shape_from_obj(shape)
                for shape in obj["expected_shape"]
            ),
        )
    raise ValueError(f"unsupported dependency kind: {kind!r}")


def world_to_document(world: DispatchWorld) -> dict[str, Any]:
    return _world_to_obj(world)


def world_from_document(document: dict[str, Any]) -> DispatchWorld:
    return _world_from_obj(document)


def metadata_to_document(metadata: BindingMetadata) -> dict[str, Any]:
    return _metadata_to_obj(metadata)


def metadata_from_document(document: dict[str, Any]) -> BindingMetadata:
    return _metadata_from_obj(document)


def dependency_to_document(
    dependency: ResearchDependency,
) -> dict[str, Any]:
    return _dependency_to_obj(dependency)


def dependency_from_document(
    document: dict[str, Any],
) -> ResearchDependency:
    return _dependency_from_obj(document)


def to_document(vector: ModelVector) -> dict[str, Any]:
    return {
        "schema": SCHEMA,
        "version": SCHEMA_VERSION,
        "world": _world_to_obj(vector.world),
        "metadata": [_metadata_to_obj(item) for item in vector.metadata],
        "dependencies": [
            _dependency_to_obj(dependency)
            for dependency in vector.dependencies
        ],
    }


def from_document(document: dict[str, Any]) -> ModelVector:
    if document.get("schema") != SCHEMA:
        raise ValueError("unsupported model-vector schema")
    if document.get("version") != SCHEMA_VERSION:
        raise ValueError("unsupported model-vector version")
    return ModelVector(
        world=_world_from_obj(document["world"]),
        metadata=tuple(
            _metadata_from_obj(item) for item in document["metadata"]
        ),
        dependencies=tuple(
            _dependency_from_obj(item)
            for item in document["dependencies"]
        ),
    )


def dumps(vector: ModelVector) -> str:
    return json.dumps(
        to_document(vector),
        sort_keys=True,
        separators=(",", ":"),
    )


def loads(payload: str) -> ModelVector:
    document = json.loads(payload)
    if not isinstance(document, dict):
        raise ValueError("model vector must decode to one JSON object")
    return from_document(document)
