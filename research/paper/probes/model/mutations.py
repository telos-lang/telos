"""Named semantic mutations for adversarial paper-model controls."""

from __future__ import annotations

from dataclasses import replace

from .core import Arm, DispatchWorld, RouteEntry, RouteKey
from .projection import BindingMetadata
from .semantic import StructuralCallCert


def drop_exact_domain_member(
    cert: StructuralCallCert,
    *,
    index: int = 0,
) -> StructuralCallCert:
    if not cert.exact_domain:
        return cert
    if index < 0 or index >= len(cert.exact_domain):
        raise IndexError(index)
    return replace(
        cert,
        exact_domain=cert.exact_domain[:index] + cert.exact_domain[index + 1 :],
    )


def drop_encoded_domain_member(
    cert: StructuralCallCert,
    *,
    index: int = 0,
) -> StructuralCallCert:
    if not cert.encoded_domain:
        return cert
    if index < 0 or index >= len(cert.encoded_domain):
        raise IndexError(index)
    return replace(
        cert,
        encoded_domain=(
            cert.encoded_domain[:index] + cert.encoded_domain[index + 1 :]
        ),
    )


def duplicate_encoded_key(
    cert: StructuralCallCert,
) -> StructuralCallCert:
    if len(cert.encoded_domain) < 2:
        return cert
    encoded = list(cert.encoded_domain)
    encoded[1] = encoded[0]
    return replace(cert, encoded_domain=tuple(encoded))


def remove_route_entry(
    world: DispatchWorld,
    *,
    receiver: str,
    selector: str,
) -> DispatchWorld:
    key = RouteKey(receiver, selector)
    return DispatchWorld(
        graph=world.graph,
        entries=tuple(entry for entry in world.entries if entry.key != key),
        generic_descriptors=world.generic_descriptors,
        world_id=world.world_id + "-missing",
    )


def replace_arm_result(
    world: DispatchWorld,
    *,
    receiver: str,
    selector: str,
    arm_id: str,
    result: str,
) -> DispatchWorld:
    key = RouteKey(receiver, selector)
    entries: list[RouteEntry] = []
    found = False
    for entry in world.entries:
        if entry.key != key:
            entries.append(entry)
            continue
        arms: list[Arm] = []
        for arm in entry.arms:
            if arm.arm_id == arm_id:
                found = True
                arms.append(replace(arm, result=result))
            else:
                arms.append(arm)
        entries.append(RouteEntry(entry.key, tuple(arms)))
    if not found:
        raise ValueError(f"arm {arm_id!r} not found at {receiver}.{selector}")
    return DispatchWorld(
        graph=world.graph,
        entries=tuple(entries),
        generic_descriptors=world.generic_descriptors,
        world_id=world.world_id + "-result-mutant",
    )


def replace_arm_body(
    world: DispatchWorld,
    *,
    receiver: str,
    selector: str,
    arm_id: str,
    binding_id: str | None = None,
    body_digest: str | None = None,
) -> DispatchWorld:
    key = RouteKey(receiver, selector)
    entries: list[RouteEntry] = []
    found = False
    for entry in world.entries:
        if entry.key != key:
            entries.append(entry)
            continue
        arms: list[Arm] = []
        for arm in entry.arms:
            if arm.arm_id == arm_id:
                found = True
                arms.append(
                    replace(
                        arm,
                        binding_id=(
                            arm.binding_id if binding_id is None else binding_id
                        ),
                        body_digest=(
                            arm.body_digest if body_digest is None else body_digest
                        ),
                    )
                )
            else:
                arms.append(arm)
        entries.append(RouteEntry(entry.key, tuple(arms)))
    if not found:
        raise ValueError(f"arm {arm_id!r} not found at {receiver}.{selector}")
    return DispatchWorld(
        graph=world.graph,
        entries=tuple(entries),
        generic_descriptors=world.generic_descriptors,
        world_id=world.world_id + "-body-mutant",
    )


def omit_binding_metadata(
    metadata: tuple[BindingMetadata, ...],
    binding_id: str,
) -> tuple[BindingMetadata, ...]:
    return tuple(item for item in metadata if item.binding_id != binding_id)


def duplicate_binding_metadata(
    metadata: tuple[BindingMetadata, ...],
    binding_id: str,
) -> tuple[BindingMetadata, ...]:
    match = next(
        (item for item in metadata if item.binding_id == binding_id),
        None,
    )
    if match is None:
        raise ValueError(f"binding metadata {binding_id!r} not found")
    return metadata + (match,)


def change_binding_body_digest(
    metadata: tuple[BindingMetadata, ...],
    *,
    binding_id: str,
    body_digest: str,
) -> tuple[BindingMetadata, ...]:
    found = False
    result = []
    for item in metadata:
        if item.binding_id == binding_id:
            found = True
            result.append(replace(item, body_digest=body_digest))
        else:
            result.append(item)
    if not found:
        raise ValueError(f"binding metadata {binding_id!r} not found")
    return tuple(result)
