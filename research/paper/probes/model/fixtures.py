"""Tiny fixed universes used by examples and unexecuted tests."""

from .core import Arm, DispatchWorld, RouteEntry, RouteKey, TypeGraph


def demo_graph() -> TypeGraph:
    types = (
        "Object",
        "Animal",
        "Dog",
        "Cat",
        "Text",
        "HtmlText",
        "Socket",
        "Never",
        "Left",
        "Right",
        "Meet",
    )
    parents = (
        ("Animal", ("Object",)),
        ("Dog", ("Animal",)),
        ("Cat", ("Animal",)),
        ("Text", ("Object",)),
        ("HtmlText", ("Text",)),
        ("Socket", ("Object",)),
        ("Left", ("Object",)),
        ("Right", ("Object",)),
        ("Meet", ("Left", "Right")),
    )
    runtime = ("Animal", "Dog", "Cat", "Text", "HtmlText", "Socket", "Meet")
    return TypeGraph(types, parents, runtime)


def base_world() -> DispatchWorld:
    graph = demo_graph()
    entries = tuple(
        RouteEntry(
            RouteKey(receiver, "format"),
            (Arm(f"base-{receiver}", ("Animal",), "Text", f"bind-{receiver}", "body-v1"),),
        )
        for receiver in ("Animal", "Dog", "Cat")
    )
    return DispatchWorld(graph, entries, (None, "G.text", "G.html"), "W0")


def route_with(world: DispatchWorld, receiver: str, selector: str, arms: tuple[Arm, ...]) -> DispatchWorld:
    entries = [entry for entry in world.entries if entry.key != RouteKey(receiver, selector)]
    entries.append(RouteEntry(RouteKey(receiver, selector), arms))
    return DispatchWorld(
        world.graph,
        tuple(entries),
        world.generic_descriptors,
        world.world_id + "'",
    )
