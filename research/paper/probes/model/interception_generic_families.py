"""Symbolic generic-family model for transformed typed-interception arms.

This model isolates the post-ratification generic obligation without modeling a
second inference engine. A route family is instantiated from one already-fixed
binder environment G. Uniform FA/FR mapping is represented structurally, so
instantiation and mapping commute by construction.

The purpose is to make two invalid implementation strategies observable:
  * re-infer G after mapping; or
  * instantiate source and exposed arms from different binder environments.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TypeAlias


@dataclass(frozen=True)
class TypeVar:
    name: str


@dataclass(frozen=True)
class TypeConst:
    name: str


@dataclass(frozen=True)
class TypeApp:
    constructor: str
    argument: "TypeExpr"


TypeExpr: TypeAlias = TypeVar | TypeConst | TypeApp
GenericEnvironment: TypeAlias = tuple[tuple[str, TypeExpr], ...]


@dataclass(frozen=True)
class GenericArmFamily:
    family_id: str
    binders: tuple[str, ...]
    parameters: tuple[TypeExpr, ...]
    result: TypeExpr


@dataclass(frozen=True)
class GroundArm:
    family_id: str
    parameters: tuple[TypeExpr, ...]
    result: TypeExpr
    generic_environment: GenericEnvironment


def _environment_map(
    environment: GenericEnvironment,
) -> dict[str, TypeExpr]:
    names = tuple(name for name, _ in environment)
    if len(set(names)) != len(names):
        raise ValueError("duplicate generic binding")
    return dict(environment)


def free_variables(expr: TypeExpr) -> frozenset[str]:
    if isinstance(expr, TypeVar):
        return frozenset((expr.name,))
    if isinstance(expr, TypeConst):
        return frozenset()
    return free_variables(expr.argument)


def instantiate_type(
    expr: TypeExpr,
    environment: GenericEnvironment,
) -> TypeExpr:
    bindings = _environment_map(environment)
    if isinstance(expr, TypeVar):
        if expr.name not in bindings:
            raise KeyError(expr.name)
        return bindings[expr.name]
    if isinstance(expr, TypeConst):
        return expr
    return TypeApp(
        expr.constructor,
        instantiate_type(expr.argument, environment),
    )


def map_type(expr: TypeExpr, constructor: str) -> TypeExpr:
    """Uniform type-level map represented as one symbolic constructor."""

    return TypeApp(constructor, expr)


def map_arm_family(
    family: GenericArmFamily,
    *,
    argument_constructor: str,
    result_constructor: str,
) -> GenericArmFamily:
    return GenericArmFamily(
        family_id=family.family_id + "@mapped",
        binders=family.binders,
        parameters=tuple(
            map_type(parameter, argument_constructor)
            for parameter in family.parameters
        ),
        result=map_type(family.result, result_constructor),
    )


def instantiate_arm(
    family: GenericArmFamily,
    environment: GenericEnvironment,
) -> GroundArm:
    bound = set(family.binders)
    supplied = {name for name, _ in environment}
    if supplied != bound:
        missing = sorted(bound - supplied)
        extra = sorted(supplied - bound)
        raise ValueError(
            "generic environment mismatch:"
            f" missing={missing} extra={extra}"
        )

    used = frozenset().union(
        *(free_variables(parameter) for parameter in family.parameters),
        free_variables(family.result),
    )
    if not used <= bound:
        raise ValueError("arm family references undeclared generic binder")

    return GroundArm(
        family_id=family.family_id,
        parameters=tuple(
            instantiate_type(parameter, environment)
            for parameter in family.parameters
        ),
        result=instantiate_type(family.result, environment),
        generic_environment=environment,
    )


def map_ground_arm(
    arm: GroundArm,
    *,
    argument_constructor: str,
    result_constructor: str,
) -> GroundArm:
    return GroundArm(
        family_id=arm.family_id + "@mapped",
        parameters=tuple(
            map_type(parameter, argument_constructor)
            for parameter in arm.parameters
        ),
        result=map_type(arm.result, result_constructor),
        generic_environment=arm.generic_environment,
    )


def map_then_instantiate(
    family: GenericArmFamily,
    environment: GenericEnvironment,
    *,
    argument_constructor: str,
    result_constructor: str,
) -> GroundArm:
    return instantiate_arm(
        map_arm_family(
            family,
            argument_constructor=argument_constructor,
            result_constructor=result_constructor,
        ),
        environment,
    )


def instantiate_then_map(
    family: GenericArmFamily,
    environment: GenericEnvironment,
    *,
    argument_constructor: str,
    result_constructor: str,
) -> GroundArm:
    return map_ground_arm(
        instantiate_arm(family, environment),
        argument_constructor=argument_constructor,
        result_constructor=result_constructor,
    )


def commutes_for_environment(
    family: GenericArmFamily,
    environment: GenericEnvironment,
    *,
    argument_constructor: str,
    result_constructor: str,
) -> bool:
    return map_then_instantiate(
        family,
        environment,
        argument_constructor=argument_constructor,
        result_constructor=result_constructor,
    ) == instantiate_then_map(
        family,
        environment,
        argument_constructor=argument_constructor,
        result_constructor=result_constructor,
    )


def unsafe_reinfer_after_mapping(
    mapped_family: GenericArmFamily,
    original_environment: GenericEnvironment,
    inferred_environment: GenericEnvironment,
) -> GroundArm:
    """DELIBERATELY UNSAFE mutant: discard fixed G after mapping."""

    _ = original_environment
    return instantiate_arm(mapped_family, inferred_environment)
