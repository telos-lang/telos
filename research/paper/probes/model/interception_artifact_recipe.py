"""Portable semantic-recipe model for typed-interception proxy artifacts.

Artifact persistence must serialize semantic construction recipes, not VM
objects or process-local evidence identities.  This model represents the
minimum proxy recipe needed by the paper-side artifact correspondence:

* promised surface identity;
* hidden target semantic type identity;
* handler requirement identity;
* optional uniform FA/FR transform;
* MappedArmOf provenance identities; and
* symbolic-rest to exact-selector topology.

The model intentionally excludes object references, overlay nodes, world IDs,
frame tokens and continuation tokens.
"""

from __future__ import annotations

from dataclasses import dataclass
import json
from typing import Any


FORBIDDEN_PROCESS_LOCAL_KEYS = frozenset(
    {
        "obj_ref",
        "object_ref",
        "overlay_id",
        "runtime_overlay",
        "class_id",
        "dispatch_world_id",
        "world_id",
        "frame_token",
        "continuation_token",
    }
)


@dataclass(frozen=True)
class HandlerRequirementRecipe:
    package: str
    requirement: str


@dataclass(frozen=True)
class TransformRecipe:
    argument_map: tuple[tuple[str, str], ...] | None
    result_map: tuple[tuple[str, str], ...]


@dataclass(frozen=True)
class MappedProvenanceRecipe:
    receiver: str
    selector: str
    generic: str | None
    exposed_arm_id: str
    source_arm_id: str


@dataclass(frozen=True)
class RestRouteRecipe:
    receiver: str
    symbolic_selector: str
    exact_selector: str
    generic: str | None


@dataclass(frozen=True)
class ProxySemanticRecipe:
    surface_type: str
    target_type: str
    handler_requirement: HandlerRequirementRecipe
    transform: TransformRecipe | None = None
    mapped_provenance: tuple[MappedProvenanceRecipe, ...] = ()
    rest_routes: tuple[RestRouteRecipe, ...] = ()


def _rows(value: Any, where: str) -> tuple[tuple[str, str], ...]:
    if not isinstance(value, list):
        raise ValueError(f"{where}: expected array")
    rows: list[tuple[str, str]] = []
    seen: set[str] = set()
    for index, row in enumerate(value):
        if (
            not isinstance(row, list)
            or len(row) != 2
            or not all(isinstance(item, str) and item for item in row)
        ):
            raise ValueError(f"{where}[{index}]: expected [source,target]")
        if row[0] in seen:
            raise ValueError(f"{where}[{index}]: duplicate source")
        seen.add(row[0])
        rows.append((row[0], row[1]))
    return tuple(rows)


def _reject_process_local_identity(value: Any, where: str = "recipe") -> None:
    if isinstance(value, dict):
        for key, child in value.items():
            normalized = str(key).lower()
            if normalized in FORBIDDEN_PROCESS_LOCAL_KEYS:
                raise ValueError(
                    f"{where}.{key}: process-local identity is not portable"
                )
            _reject_process_local_identity(child, f"{where}.{key}")
    elif isinstance(value, list):
        for index, child in enumerate(value):
            _reject_process_local_identity(child, f"{where}[{index}]")


def encode_proxy_recipe(recipe: ProxySemanticRecipe) -> dict[str, Any]:
    transform = None
    if recipe.transform is not None:
        transform = {
            "argument_map": (
                None
                if recipe.transform.argument_map is None
                else [list(row) for row in recipe.transform.argument_map]
            ),
            "result_map": [
                list(row) for row in recipe.transform.result_map
            ],
        }

    return {
        "schema_version": 1,
        "kind": "typed_interception_proxy",
        "surface_type": recipe.surface_type,
        "target_type": recipe.target_type,
        "handler_requirement": {
            "package": recipe.handler_requirement.package,
            "requirement": recipe.handler_requirement.requirement,
        },
        "transform": transform,
        "mapped_provenance": [
            {
                "receiver": row.receiver,
                "selector": row.selector,
                "generic": row.generic,
                "exposed_arm_id": row.exposed_arm_id,
                "source_arm_id": row.source_arm_id,
            }
            for row in recipe.mapped_provenance
        ],
        "rest_routes": [
            {
                "receiver": row.receiver,
                "symbolic_selector": row.symbolic_selector,
                "exact_selector": row.exact_selector,
                "generic": row.generic,
            }
            for row in recipe.rest_routes
        ],
    }


def decode_proxy_recipe(document: dict[str, Any]) -> ProxySemanticRecipe:
    _reject_process_local_identity(document)

    if document.get("schema_version") != 1:
        raise ValueError("unsupported proxy recipe schema")
    if document.get("kind") != "typed_interception_proxy":
        raise ValueError("unexpected artifact recipe kind")

    requirement = document.get("handler_requirement")
    if not isinstance(requirement, dict):
        raise ValueError("handler_requirement: expected object")
    package = requirement.get("package")
    name = requirement.get("requirement")
    if not isinstance(package, str) or not package:
        raise ValueError("handler_requirement.package: expected string")
    if not isinstance(name, str) or not name:
        raise ValueError("handler_requirement.requirement: expected string")

    surface_type = document.get("surface_type")
    target_type = document.get("target_type")
    if not isinstance(surface_type, str) or not surface_type:
        raise ValueError("surface_type: expected string")
    if not isinstance(target_type, str) or not target_type:
        raise ValueError("target_type: expected string")

    transform_document = document.get("transform")
    transform: TransformRecipe | None
    if transform_document is None:
        transform = None
    else:
        if not isinstance(transform_document, dict):
            raise ValueError("transform: expected object/null")
        argument_rows = transform_document.get("argument_map")
        transform = TransformRecipe(
            argument_map=(
                None
                if argument_rows is None
                else _rows(argument_rows, "transform.argument_map")
            ),
            result_map=_rows(
                transform_document.get("result_map"),
                "transform.result_map",
            ),
        )

    provenance_document = document.get("mapped_provenance", [])
    if not isinstance(provenance_document, list):
        raise ValueError("mapped_provenance: expected array")
    provenance: list[MappedProvenanceRecipe] = []
    for index, row in enumerate(provenance_document):
        if not isinstance(row, dict):
            raise ValueError(
                f"mapped_provenance[{index}]: expected object"
            )
        provenance.append(
            MappedProvenanceRecipe(
                receiver=row["receiver"],
                selector=row["selector"],
                generic=row.get("generic"),
                exposed_arm_id=row["exposed_arm_id"],
                source_arm_id=row["source_arm_id"],
            )
        )

    rest_document = document.get("rest_routes", [])
    if not isinstance(rest_document, list):
        raise ValueError("rest_routes: expected array")
    rest_routes: list[RestRouteRecipe] = []
    for index, row in enumerate(rest_document):
        if not isinstance(row, dict):
            raise ValueError(f"rest_routes[{index}]: expected object")
        rest_routes.append(
            RestRouteRecipe(
                receiver=row["receiver"],
                symbolic_selector=row["symbolic_selector"],
                exact_selector=row["exact_selector"],
                generic=row.get("generic"),
            )
        )

    return ProxySemanticRecipe(
        surface_type=surface_type,
        target_type=target_type,
        handler_requirement=HandlerRequirementRecipe(package, name),
        transform=transform,
        mapped_provenance=tuple(provenance),
        rest_routes=tuple(rest_routes),
    )


def canonical_recipe_json(recipe: ProxySemanticRecipe) -> str:
    """Stable semantic serialization independent of process identity."""

    return json.dumps(
        encode_proxy_recipe(recipe),
        sort_keys=True,
        separators=(",", ":"),
    )


def unsafe_attach_process_local_overlay(
    recipe: ProxySemanticRecipe,
    overlay_id: int,
) -> dict[str, Any]:
    """DELIBERATELY UNSAFE mutant: persist a runtime overlay identity."""

    document = encode_proxy_recipe(recipe)
    document["overlay_id"] = overlay_id
    return document
