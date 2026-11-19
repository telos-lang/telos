"""Live handler requirement-resolution model for typed interception.

A proxy retains semantic handler *requirement identity*, not the implementation
body that happened to satisfy that requirement when the proxy was created.
Every intercepted send resolves the retained requirement in the current
accepted handler world.

This isolates PROXY-HANDLER-LIVE from ordinary route dispatch. It deliberately
models the two invalid strategies the production correspondence must exclude:

* capture/freeze the creation-time handler body; and
* perform selector-text lookup instead of resolving the semantic requirement.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class HandlerRequirement:
    package: str
    trait: str
    surface: str
    method: str


@dataclass(frozen=True)
class HandlerImplementation:
    implementation_id: str
    requirement: HandlerRequirement
    body_id: str
    selector_text: str = "around"


@dataclass(frozen=True)
class HandlerWorld:
    world_id: str
    implementations: tuple[HandlerImplementation, ...]

    def resolve(
        self,
        requirement: HandlerRequirement,
    ) -> HandlerImplementation | None:
        matches = tuple(
            implementation
            for implementation in self.implementations
            if implementation.requirement == requirement
        )
        if len(matches) != 1:
            return None
        return matches[0]

    def lookup_by_selector_text(
        self,
        selector_text: str,
    ) -> HandlerImplementation | None:
        matches = tuple(
            implementation
            for implementation in self.implementations
            if implementation.selector_text == selector_text
        )
        if len(matches) != 1:
            return None
        return matches[0]


@dataclass(frozen=True)
class LiveHandlerProxy:
    proxy_id: str
    requirement: HandlerRequirement


@dataclass(frozen=True)
class FrozenHandlerProxy:
    proxy_id: str
    requirement: HandlerRequirement
    captured_implementation: HandlerImplementation


@dataclass(frozen=True)
class HandlerInvocation:
    ok: bool
    world_id: str
    implementation_id: str | None = None
    body_id: str | None = None
    reasons: tuple[str, ...] = ()


def create_live_proxy(
    world: HandlerWorld,
    *,
    proxy_id: str,
    requirement: HandlerRequirement,
) -> LiveHandlerProxy:
    if world.resolve(requirement) is None:
        raise ValueError("handler requirement is not uniquely satisfied")
    return LiveHandlerProxy(proxy_id, requirement)


def invoke_live_handler(
    world: HandlerWorld,
    proxy: LiveHandlerProxy,
) -> HandlerInvocation:
    implementation = world.resolve(proxy.requirement)
    if implementation is None:
        return HandlerInvocation(
            False,
            world.world_id,
            reasons=("HANDLER_REQUIREMENT_NOT_UNIQUELY_RESOLVED",),
        )
    return HandlerInvocation(
        True,
        world.world_id,
        implementation.implementation_id,
        implementation.body_id,
    )


def unsafe_create_frozen_proxy(
    world: HandlerWorld,
    *,
    proxy_id: str,
    requirement: HandlerRequirement,
) -> FrozenHandlerProxy:
    """DELIBERATELY UNSAFE mutant: retain creation-time implementation."""

    implementation = world.resolve(requirement)
    if implementation is None:
        raise ValueError("handler requirement is not uniquely satisfied")
    return FrozenHandlerProxy(proxy_id, requirement, implementation)


def unsafe_invoke_frozen_handler(
    world: HandlerWorld,
    proxy: FrozenHandlerProxy,
) -> HandlerInvocation:
    """DELIBERATELY UNSAFE mutant: ignore current-world requirement resolution."""

    return HandlerInvocation(
        True,
        world.world_id,
        proxy.captured_implementation.implementation_id,
        proxy.captured_implementation.body_id,
    )


def unsafe_invoke_by_selector_text(
    world: HandlerWorld,
    proxy: LiveHandlerProxy,
    *,
    selector_text: str = "around",
) -> HandlerInvocation:
    """DELIBERATELY UNSAFE mutant: recover handler by method spelling."""

    _ = proxy
    implementation = world.lookup_by_selector_text(selector_text)
    if implementation is None:
        return HandlerInvocation(
            False,
            world.world_id,
            reasons=("HANDLER_SELECTOR_TEXT_LOOKUP_AMBIGUOUS_OR_MISSING",),
        )
    return HandlerInvocation(
        True,
        world.world_id,
        implementation.implementation_id,
        implementation.body_id,
    )
