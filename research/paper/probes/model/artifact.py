"""Portable source-free research artifacts for the bounded paper model.

This is NOT the Telos .telosc format. It is an independent Python artifact used
to exercise P11/P12 concepts over the research calculus:

* complete checked machine bodies and dependencies survive serialization;
* source-free loading has no source/compiler callback;
* schema/size/digest/identity errors fail before visibility;
* every serialized Send certificate must be retained by its body;
* every body dependency must be retained by its owning code registration; and
* loading re-runs body typing, candidate validation, projection, and body linkage.

SHA-256 fields are integrity checks, not authentication. An adversary able to
rewrite the artifact can recompute them; production artifact authenticity is a
separate trust/policy question.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

from dataclasses import dataclass
import hashlib
import json
from typing import Any

from .checker import ResearchDependency
from .codec import (
    dependency_from_document,
    dependency_to_document,
    metadata_from_document,
    metadata_to_document,
    world_from_document,
    world_to_document,
)
from .core import DispatchWorld
from .decisions import Decision, ReasonCode
from .machine import (
    Body,
    CodeRegistration,
    Expr,
    Let,
    Literal,
    Local,
    Operand,
    PublishedRoot,
    Return,
    Send,
    Value,
    build_root,
    check_body,
)
from .projection import BindingMetadata
from .semantic import StructuralCallCert


SCHEMA = "behavior-world-research-artifact"
SCHEMA_VERSION = 1


@dataclass(frozen=True)
class ArtifactLimits:
    max_bytes: int = 4 * 1024 * 1024
    max_route_entries: int = 4096
    max_binding_metadata: int = 4096
    max_bodies: int = 4096
    max_registrations: int = 4096
    max_dependencies: int = 65536
    max_body_depth: int = 256


@dataclass(frozen=True)
class ResearchArtifact:
    artifact_id: str
    module_id: str
    world: DispatchWorld
    metadata: tuple[BindingMetadata, ...]
    bodies: tuple[Body, ...]
    registrations: tuple[CodeRegistration, ...]


@dataclass(frozen=True)
class LoadedArtifact:
    artifact: ResearchArtifact
    root: PublishedRoot
    source_fallback_count: int = 0
    compiler_invocation_count: int = 0


@dataclass(frozen=True)
class ArtifactLoadResult:
    decision: Decision
    loaded: LoadedArtifact | None = None


class _ArtifactMalformed(ValueError):
    pass


def _canonical_json(document: Any) -> str:
    return json.dumps(
        document,
        sort_keys=True,
        separators=(",", ":"),
        ensure_ascii=False,
    )


def _digest(document: Any) -> str:
    return hashlib.sha256(
        _canonical_json(document).encode("utf-8")
    ).hexdigest()


def _portable_payload(value: object | None) -> object | None:
    if value is None or isinstance(value, (str, int, float, bool)):
        return value
    raise _ArtifactMalformed(
        "literal payload is not portable in the research artifact"
    )


def _operand_to_document(operand: Operand) -> dict[str, Any]:
    if isinstance(operand, Local):
        return {
            "kind": "local",
            "index": operand.index,
        }
    if isinstance(operand, Literal):
        return {
            "kind": "literal",
            "type_id": operand.value.type_id,
            "payload": _portable_payload(operand.value.payload),
        }
    raise _ArtifactMalformed("unsupported operand")


def _operand_from_document(document: dict[str, Any]) -> Operand:
    kind = document.get("kind")
    if kind == "local":
        index = document.get("index")
        if not isinstance(index, int) or isinstance(index, bool) or index < 0:
            raise _ArtifactMalformed("invalid local operand")
        return Local(index)
    if kind == "literal":
        type_id = document.get("type_id")
        if not isinstance(type_id, str) or not type_id:
            raise _ArtifactMalformed("invalid literal type")
        payload = document.get("payload")
        if payload is not None and not isinstance(
            payload,
            (str, int, float, bool),
        ):
            raise _ArtifactMalformed("invalid literal payload")
        return Literal(Value(type_id, payload))
    raise _ArtifactMalformed("unknown operand kind")


def _expr_to_document(expr: Expr) -> dict[str, Any]:
    if isinstance(expr, Return):
        return {
            "kind": "return",
            "operand": _operand_to_document(expr.operand),
        }
    if isinstance(expr, Let):
        return {
            "kind": "let",
            "bound": _expr_to_document(expr.bound),
            "body": _expr_to_document(expr.body),
        }
    if isinstance(expr, Send):
        return {
            "kind": "send",
            "cert": dependency_to_document(expr.cert),
            "receiver": _operand_to_document(expr.receiver),
            "arguments": [
                _operand_to_document(argument)
                for argument in expr.arguments
            ],
        }
    raise _ArtifactMalformed("unsupported expression")


def _expr_from_document(
    document: dict[str, Any],
    *,
    depth: int,
    limits: ArtifactLimits,
) -> Expr:
    if depth > limits.max_body_depth:
        raise _ArtifactMalformed("body expression depth exceeds limit")

    kind = document.get("kind")
    if kind == "return":
        operand = document.get("operand")
        if not isinstance(operand, dict):
            raise _ArtifactMalformed("return operand must be an object")
        return Return(_operand_from_document(operand))

    if kind == "let":
        bound = document.get("bound")
        body = document.get("body")
        if not isinstance(bound, dict) or not isinstance(body, dict):
            raise _ArtifactMalformed("let children must be objects")
        return Let(
            _expr_from_document(
                bound,
                depth=depth + 1,
                limits=limits,
            ),
            _expr_from_document(
                body,
                depth=depth + 1,
                limits=limits,
            ),
        )

    if kind == "send":
        cert_document = document.get("cert")
        receiver = document.get("receiver")
        arguments = document.get("arguments")
        if (
            not isinstance(cert_document, dict)
            or not isinstance(receiver, dict)
            or not isinstance(arguments, list)
            or any(not isinstance(item, dict) for item in arguments)
        ):
            raise _ArtifactMalformed("malformed send expression")
        dependency = dependency_from_document(cert_document)
        if not isinstance(dependency, StructuralCallCert):
            raise _ArtifactMalformed(
                "Send must carry a StructuralCallCert"
            )
        return Send(
            dependency,
            _operand_from_document(receiver),
            tuple(
                _operand_from_document(item)
                for item in arguments
            ),
        )

    raise _ArtifactMalformed("unknown expression kind")


def required_send_dependencies(
    expr: Expr,
) -> tuple[StructuralCallCert, ...]:
    """Collect every certificate embedded in executable Send syntax."""

    ordered: list[StructuralCallCert] = []
    seen: set[StructuralCallCert] = set()

    def visit(node: Expr) -> None:
        if isinstance(node, Send):
            if node.cert not in seen:
                seen.add(node.cert)
                ordered.append(node.cert)
            return
        if isinstance(node, Let):
            visit(node.bound)
            visit(node.body)

    visit(expr)
    return tuple(ordered)


def _body_payload(body: Body) -> dict[str, Any]:
    return {
        "code_id": body.code_id,
        "body_id": body.body_id,
        "body_digest": body.body_digest,
        "receiver_bound": body.receiver_bound,
        "argument_bounds": list(body.argument_bounds),
        "result_bound": body.result_bound,
        "expr": _expr_to_document(body.expr),
        "dependencies": [
            dependency_to_document(dependency)
            for dependency in body.dependencies
        ],
    }


def _body_to_document(body: Body) -> dict[str, Any]:
    payload = _body_payload(body)
    return {
        **payload,
        "payload_digest": _digest(payload),
    }


def _body_from_document(
    document: dict[str, Any],
    limits: ArtifactLimits,
) -> Body:
    payload_digest = document.get("payload_digest")
    if not isinstance(payload_digest, str) or not payload_digest:
        raise _ArtifactMalformed("body payload digest is missing")

    payload = {
        key: value
        for key, value in document.items()
        if key != "payload_digest"
    }
    if _digest(payload) != payload_digest:
        raise _ArtifactMalformed("BODY_PAYLOAD_DIGEST_MISMATCH")

    for field in (
        "code_id",
        "body_id",
        "body_digest",
        "receiver_bound",
        "result_bound",
    ):
        if not isinstance(payload.get(field), str) or not payload[field]:
            raise _ArtifactMalformed(f"body missing {field}")

    argument_bounds = payload.get("argument_bounds")
    dependencies = payload.get("dependencies")
    expr_document = payload.get("expr")
    if (
        not isinstance(argument_bounds, list)
        or any(not isinstance(item, str) or not item for item in argument_bounds)
        or not isinstance(dependencies, list)
        or any(not isinstance(item, dict) for item in dependencies)
        or not isinstance(expr_document, dict)
    ):
        raise _ArtifactMalformed("malformed body payload")

    body = Body(
        code_id=payload["code_id"],
        body_id=payload["body_id"],
        body_digest=payload["body_digest"],
        receiver_bound=payload["receiver_bound"],
        argument_bounds=tuple(argument_bounds),
        result_bound=payload["result_bound"],
        expr=_expr_from_document(
            expr_document,
            depth=0,
            limits=limits,
        ),
        dependencies=tuple(
            dependency_from_document(item)
            for item in dependencies
        ),
    )

    if any(
        dependency not in body.dependencies
        for dependency in required_send_dependencies(body.expr)
    ):
        raise _ArtifactMalformed("BODY_DEPENDENCY_INCOMPLETE")

    return body


def _registration_to_document(
    registration: CodeRegistration,
) -> dict[str, Any]:
    return {
        "code_id": registration.code_id,
        "body_ids": list(registration.body_ids),
        "dependencies": [
            dependency_to_document(dependency)
            for dependency in registration.dependencies
        ],
    }


def _registration_from_document(
    document: dict[str, Any],
) -> CodeRegistration:
    code_id = document.get("code_id")
    body_ids = document.get("body_ids")
    dependencies = document.get("dependencies")
    if (
        not isinstance(code_id, str)
        or not code_id
        or not isinstance(body_ids, list)
        or any(not isinstance(item, str) or not item for item in body_ids)
        or not isinstance(dependencies, list)
        or any(not isinstance(item, dict) for item in dependencies)
    ):
        raise _ArtifactMalformed("malformed code registration")
    return CodeRegistration(
        code_id=code_id,
        body_ids=tuple(body_ids),
        dependencies=tuple(
            dependency_from_document(item)
            for item in dependencies
        ),
    )


def _artifact_payload(
    artifact: ResearchArtifact,
) -> dict[str, Any]:
    return {
        "schema": SCHEMA,
        "version": SCHEMA_VERSION,
        "artifact_id": artifact.artifact_id,
        "module_id": artifact.module_id,
        "world": world_to_document(artifact.world),
        "metadata": [
            metadata_to_document(item)
            for item in artifact.metadata
        ],
        "bodies": [
            _body_to_document(body)
            for body in artifact.bodies
        ],
        "registrations": [
            _registration_to_document(registration)
            for registration in artifact.registrations
        ],
    }


def to_document(
    artifact: ResearchArtifact,
) -> dict[str, Any]:
    payload = _artifact_payload(artifact)
    return {
        **payload,
        "artifact_digest": _digest(payload),
    }


def dumps_artifact(
    artifact: ResearchArtifact,
) -> str:
    return _canonical_json(to_document(artifact))


def recompute_integrity(
    document: dict[str, Any],
    *,
    recompute_body_digests: bool = True,
) -> dict[str, Any]:
    """Return a copied document with research integrity hashes recomputed.

    This is intentionally public for mutation controls. It demonstrates that
    SHA fields are not authenticity: semantic verification must still reject a
    maliciously rewritten artifact whose checksums have been recomputed.
    """

    copied = json.loads(_canonical_json(document))
    if recompute_body_digests:
        bodies = copied.get("bodies")
        if isinstance(bodies, list):
            for body in bodies:
                if isinstance(body, dict):
                    payload = {
                        key: value
                        for key, value in body.items()
                        if key != "payload_digest"
                    }
                    body["payload_digest"] = _digest(payload)

    unsigned = {
        key: value
        for key, value in copied.items()
        if key != "artifact_digest"
    }
    copied["artifact_digest"] = _digest(unsigned)
    return copied


def _reject(reason: ReasonCode, detail: str | None = None) -> ArtifactLoadResult:
    reasons: tuple[str | ReasonCode, ...]
    if detail is None:
        reasons = (reason,)
    else:
        reasons = (reason, detail)
    return ArtifactLoadResult(
        Decision.reject(*reasons),
        None,
    )


def _check_limits(
    document: dict[str, Any],
    limits: ArtifactLimits,
) -> None:
    world = document.get("world")
    metadata = document.get("metadata")
    bodies = document.get("bodies")
    registrations = document.get("registrations")

    if not isinstance(world, dict):
        raise _ArtifactMalformed("world section missing")
    entries = world.get("entries")
    if not isinstance(entries, list):
        raise _ArtifactMalformed("world entries missing")
    if len(entries) > limits.max_route_entries:
        raise OverflowError("route entry limit exceeded")

    if not isinstance(metadata, list):
        raise _ArtifactMalformed("metadata section missing")
    if len(metadata) > limits.max_binding_metadata:
        raise OverflowError("binding metadata limit exceeded")

    if not isinstance(bodies, list):
        raise _ArtifactMalformed("bodies section missing")
    if len(bodies) > limits.max_bodies:
        raise OverflowError("body limit exceeded")

    if not isinstance(registrations, list):
        raise _ArtifactMalformed("registrations section missing")
    if len(registrations) > limits.max_registrations:
        raise OverflowError("registration limit exceeded")

    dependency_count = 0
    for body in bodies:
        if not isinstance(body, dict):
            raise _ArtifactMalformed("body entry must be an object")
        dependencies = body.get("dependencies")
        if not isinstance(dependencies, list):
            raise _ArtifactMalformed("body dependencies missing")
        dependency_count += len(dependencies)
    for registration in registrations:
        if not isinstance(registration, dict):
            raise _ArtifactMalformed("registration must be an object")
        dependencies = registration.get("dependencies")
        if not isinstance(dependencies, list):
            raise _ArtifactMalformed("registration dependencies missing")
        dependency_count += len(dependencies)
    if dependency_count > limits.max_dependencies:
        raise OverflowError("dependency limit exceeded")


def loads_artifact(
    payload: str,
    *,
    limits: ArtifactLimits | None = None,
) -> ArtifactLoadResult:
    """Load and verify one complete research artifact without source fallback."""

    limits = limits or ArtifactLimits()
    if len(payload.encode("utf-8")) > limits.max_bytes:
        return _reject(ReasonCode.ARTIFACT_TOO_LARGE)

    try:
        document = json.loads(payload)
    except json.JSONDecodeError as error:
        return _reject(
            ReasonCode.ARTIFACT_MALFORMED,
            f"JSON:{error.msg}",
        )

    if not isinstance(document, dict):
        return _reject(ReasonCode.ARTIFACT_MALFORMED)

    if (
        document.get("schema") != SCHEMA
        or document.get("version") != SCHEMA_VERSION
    ):
        return _reject(ReasonCode.ARTIFACT_SCHEMA_UNSUPPORTED)

    try:
        _check_limits(document, limits)
    except OverflowError as error:
        return _reject(
            ReasonCode.ARTIFACT_TOO_LARGE,
            str(error),
        )
    except _ArtifactMalformed as error:
        return _reject(
            ReasonCode.ARTIFACT_MALFORMED,
            str(error),
        )

    artifact_digest = document.get("artifact_digest")
    if not isinstance(artifact_digest, str) or not artifact_digest:
        return _reject(ReasonCode.ARTIFACT_DIGEST_MISMATCH)

    unsigned = {
        key: value
        for key, value in document.items()
        if key != "artifact_digest"
    }
    if _digest(unsigned) != artifact_digest:
        return _reject(ReasonCode.ARTIFACT_DIGEST_MISMATCH)

    try:
        artifact_id = document.get("artifact_id")
        module_id = document.get("module_id")
        if (
            not isinstance(artifact_id, str)
            or not artifact_id
            or not isinstance(module_id, str)
            or not module_id
        ):
            raise _ArtifactMalformed("artifact/module identity missing")

        world = world_from_document(document["world"])
        metadata = tuple(
            metadata_from_document(item)
            for item in document["metadata"]
        )
        bodies = tuple(
            _body_from_document(item, limits)
            for item in document["bodies"]
        )
        registrations = tuple(
            _registration_from_document(item)
            for item in document["registrations"]
        )
    except _ArtifactMalformed as error:
        message = str(error)
        reason = (
            ReasonCode.ARTIFACT_DIGEST_MISMATCH
            if "DIGEST_MISMATCH" in message
            else (
                ReasonCode.ARTIFACT_DEPENDENCY_INCOMPLETE
                if "DEPENDENCY_INCOMPLETE" in message
                else ReasonCode.ARTIFACT_MALFORMED
            )
        )
        return _reject(reason, message)
    except (KeyError, TypeError, ValueError) as error:
        return _reject(
            ReasonCode.ARTIFACT_MALFORMED,
            str(error),
        )

    if (
        len({item.binding_id for item in metadata}) != len(metadata)
        or len({body.body_id for body in bodies}) != len(bodies)
        or len({registration.code_id for registration in registrations})
        != len(registrations)
    ):
        return _reject(ReasonCode.ARTIFACT_DUPLICATE_ID)

    body_map = {body.body_id: body for body in bodies}
    for registration in registrations:
        for body_id in registration.body_ids:
            body = body_map.get(body_id)
            if body is None or body.code_id != registration.code_id:
                return _reject(
                    ReasonCode.ARTIFACT_MALFORMED,
                    "registration/body ownership mismatch",
                )
            if any(
                dependency not in registration.dependencies
                for dependency in body.dependencies
            ):
                return _reject(
                    ReasonCode.ARTIFACT_DEPENDENCY_INCOMPLETE,
                    "registration omitted body dependency",
                )

    artifact = ResearchArtifact(
        artifact_id=artifact_id,
        module_id=module_id,
        world=world,
        metadata=metadata,
        bodies=bodies,
        registrations=registrations,
    )

    for body in artifact.bodies:
        checked = check_body(artifact.world.graph, body)
        if not checked.accepted:
            return ArtifactLoadResult(checked, None)

    built = build_root(
        artifact.world,
        artifact.metadata,
        artifact.registrations,
        artifact.bodies,
    )
    if not built.decision.accepted or built.root is None:
        return ArtifactLoadResult(built.decision, None)

    return ArtifactLoadResult(
        Decision.accept(),
        LoadedArtifact(
            artifact=artifact,
            root=built.root,
        ),
    )
