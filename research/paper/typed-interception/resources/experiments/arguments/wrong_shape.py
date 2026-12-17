"""The ParamSpec adapter preserves positional-only and keyword-only parameters."""

from aegis.argument_mapping import adapt


def lower(name: str, /, *, entry: str) -> str:
    return name + entry


def source(value: str) -> str:
    return value


def invalid() -> None:
    mapped = adapt(lower, source, source)
    mapped(name="app", entry="main")
