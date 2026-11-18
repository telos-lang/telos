"""Offline oracle for typed-interception traces (schema 3).

This checker is research infrastructure, not the Telos runtime.  It consumes an
independently reviewed manifest plus a serialized trace and verifies the
cross-layer invariants a production correspondence experiment must expose.

Schema 3 follows the dispatch suite ratified on 2026-11-16 and the mediation
machine of ``formal/TypedInterceptionMachine.v``:

* every non-reserved call reaches the handler: there is no final-route bypass
  and no direct target return to the caller (FINAL-INHERITANCE-ONLY,
  PROXY-FINAL-MEDIATED); ``target_final`` is accepted as reflection metadata
  and has no effect on the lifecycle;
* a transforming proxy traces the exposed arm it selected in its admitted
  exposed route set and the source arm from MappedArmOf provenance; there is no
  Rekey event (XFORM-NO-REKEY) and no source preselection
  (XFORM-NO-SOURCE-PRESELECT);
* handler returns are bounded by the selected exposed arm; Proceed targets
  and their results are bounded by the source arm;
* a proven site delivers unchecked and never rejects; a checked site runs the
  outer boundary test, and a rejected value is still inside the exposed arm.

Lifecycle per invocation, in sequence order::

    interception_enter
    (proceed_select target_return)*
    handler_return
    deliver | boundary_reject

Schema-2 manifests (``entry_target_arm``, ``rekey_arm``, ``handler_mode``,
``handler_result_bound``, ``arm``) are refused, not reinterpreted.
"""

from __future__ import annotations

import argparse
import json
from collections import defaultdict
from pathlib import Path
from typing import Any

SCHEMA_VERSION = 3

PRE_RATIFICATION_FIELDS = (
    "arm",
    "entry_target_arm",
    "rekey_arm",
    "handler_mode",
    "handler_result_bound",
    "caller_result_type",
)

FORBIDDEN_KINDS = frozenset(
    {
        "untyped_message_dispatch",
        "dynamic_result_cast",
        "forged_invocation",
        "final_bypass",
        "rekey",
        "source_preselect",
    }
)

LIFECYCLE_KINDS = frozenset(
    {
        "interception_enter",
        "proceed_select",
        "target_return",
        "handler_return",
        "deliver",
        "boundary_reject",
    }
)


class TraceError(ValueError):
    pass


def _load(path: Path) -> dict[str, Any]:
    value = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise TraceError(f"{path}: top-level JSON must be an object")
    return value


def _require_object(value: Any, where: str) -> dict[str, Any]:
    if not isinstance(value, dict):
        raise TraceError(f"{where}: expected object")
    return value


def _require_list(value: Any, where: str) -> list[Any]:
    if not isinstance(value, list):
        raise TraceError(f"{where}: expected array")
    return value


def _require_type(value: Any, where: str) -> str:
    if not isinstance(value, str) or not value:
        raise TraceError(f"{where}: expected nonempty type string")
    return value


def _key_shape(
    value: Any,
    where: str,
    *,
    arm_id_required: bool = False,
) -> dict[str, Any]:
    obj = _require_object(value, where)
    required = ("selector", "generic", "arguments", "result")
    missing = [field for field in required if field not in obj]
    if missing:
        raise TraceError(f"{where}: missing fields {','.join(missing)}")
    if not isinstance(obj["selector"], str) or not obj["selector"]:
        raise TraceError(f"{where}.selector: expected nonempty string")
    if obj["generic"] is not None and not isinstance(obj["generic"], str):
        raise TraceError(f"{where}.generic: expected string or null")
    args = _require_list(obj["arguments"], f"{where}.arguments")
    if any(not isinstance(item, str) or not item for item in args):
        raise TraceError(f"{where}.arguments: expected nonempty strings")
    _require_type(obj["result"], f"{where}.result")
    if arm_id_required and (
        not isinstance(obj.get("arm_id"), str) or not obj["arm_id"]
    ):
        raise TraceError(f"{where}.arm_id: required")
    return {
        "selector": obj["selector"],
        "generic": obj["generic"],
        "arguments": tuple(args),
        "result": obj["result"],
        **({"arm_id": obj["arm_id"]} if "arm_id" in obj else {}),
    }


def _call_key(key: dict[str, Any]) -> dict[str, Any]:
    """Drop arm identity from an already-normalized key."""

    return {
        "selector": key["selector"],
        "generic": key["generic"],
        "arguments": key["arguments"],
        "result": key["result"],
    }


def _exact_call_shape(value: Any, where: str) -> dict[str, Any]:
    obj = _require_object(value, where)
    required = ("receiver", "selector", "generic", "arguments")
    missing = [field for field in required if field not in obj]
    if missing:
        raise TraceError(f"{where}: missing fields {','.join(missing)}")
    args = _require_list(obj["arguments"], f"{where}.arguments")
    return {
        "receiver": obj["receiver"],
        "selector": obj["selector"],
        "generic": obj["generic"],
        "arguments": tuple(args),
    }


def _continuation_token_shape(
    value: Any,
    where: str,
) -> tuple[int, int, int, int]:
    obj = _require_object(value, where)
    required = ("fiber_seq", "frame_index", "generation", "ordinal")
    missing = [field for field in required if field not in obj]
    if missing:
        raise TraceError(
            f"{where}: missing fields {','.join(missing)}"
        )
    values = tuple(obj[field] for field in required)
    if any(not isinstance(item, int) or item < 0 for item in values):
        raise TraceError(
            f"{where}: continuation token fields must be nonnegative integers"
        )
    if values[0] == 0:
        raise TraceError(
            f"{where}.fiber_seq: expected positive fiber sequence"
        )
    return values


def _type_map(value: Any, where: str) -> dict[str, str] | None:
    if value is None:
        return None
    rows = _require_list(value, where)
    table: dict[str, str] = {}
    for index, row in enumerate(rows):
        if (
            not isinstance(row, list)
            or len(row) != 2
            or not all(isinstance(item, str) and item for item in row)
        ):
            raise TraceError(f"{where}[{index}]: expected [source,target]")
        if row[0] in table:
            raise TraceError(f"{where}[{index}]: duplicate map source")
        table[row[0]] = row[1]
    return table


class Subtyping:
    def __init__(
        self,
        pairs: list[Any],
        declared_types: list[Any] | None = None,
    ) -> None:
        self.parents: dict[str, set[str]] = defaultdict(set)
        self.types: set[str] = set()
        self.complete_type_universe_declared = bool(declared_types)

        if declared_types is not None:
            for index, type_id in enumerate(declared_types):
                if not isinstance(type_id, str) or not type_id:
                    raise TraceError(
                        f"type_universe[{index}]: expected nonempty string"
                    )
                if type_id in self.types:
                    raise TraceError(
                        f"type_universe[{index}]: duplicate type identity"
                    )
                self.types.add(type_id)

        for index, pair in enumerate(pairs):
            if (
                not isinstance(pair, list)
                or len(pair) != 2
                or not all(isinstance(item, str) and item for item in pair)
            ):
                raise TraceError(
                    f"subtype_pairs[{index}]: expected [child,parent]"
                )
            child, parent = pair
            self.types.add(child)
            self.types.add(parent)
            self.parents[child].add(parent)

    def is_subtype(self, child: str, parent: str) -> bool:
        if child == parent:
            return True
        pending = list(self.parents.get(child, ()))
        seen: set[str] = set()
        while pending:
            current = pending.pop()
            if current == parent:
                return True
            if current in seen:
                continue
            seen.add(current)
            pending.extend(self.parents.get(current, ()))
        return False

    def vector_leq(
        self,
        left: tuple[str, ...],
        right: tuple[str, ...],
    ) -> bool:
        return len(left) == len(right) and all(
            self.is_subtype(a, b)
            for a, b in zip(left, right)
        )


def _check_manifest_call(
    invocation_id: str,
    spec: dict[str, Any],
    subtype: Subtyping,
) -> dict[str, Any]:
    where = f"calls.{invocation_id}"
    for field in PRE_RATIFICATION_FIELDS:
        if field in spec:
            raise TraceError(
                f"{invocation_id}: pre-ratification field {field} "
                f"is not part of schema {SCHEMA_VERSION}"
            )

    site = _key_shape(spec.get("site"), f"{where}.site")
    exposed = _key_shape(
        spec.get("exposed_arm"),
        f"{where}.exposed_arm",
        arm_id_required=True,
    )
    source = _key_shape(
        spec.get("source_arm"),
        f"{where}.source_arm",
        arm_id_required=True,
    )
    exact = _exact_call_shape(spec.get("exact_call"), f"{where}.exact_call")

    mode = spec.get("site_mode")
    if mode not in ("proven", "checked"):
        raise TraceError(f"{invocation_id}: site_mode must be proven or checked")

    if site["selector"] != exposed["selector"]:
        raise TraceError(f"{invocation_id}: Site/exposed selector mismatch")
    if site["selector"] != exact["selector"]:
        raise TraceError(f"{invocation_id}: Site/exact selector mismatch")
    if exposed["selector"] != source["selector"]:
        raise TraceError(f"{invocation_id}: exposed/source selector mismatch")
    if not (
        site["generic"]
        == exposed["generic"]
        == source["generic"]
        == exact["generic"]
    ):
        raise TraceError(f"{invocation_id}: generic descriptor mismatch")
    if not subtype.vector_leq(exact["arguments"], exposed["arguments"]):
        raise TraceError(f"{invocation_id}: exact arguments outside exposed arm")
    if not subtype.vector_leq(exact["arguments"], site["arguments"]):
        raise TraceError(f"{invocation_id}: exact arguments outside Site")

    transform = spec.get("transform")
    if transform is None:
        if exposed != source:
            raise TraceError(
                f"{invocation_id}: plain interception exposed arm must be the source arm"
            )
        argument_map = result_map = None
    else:
        transform = _require_object(transform, f"{where}.transform")
        argument_map = _type_map(
            transform.get("argument_map"),
            f"{where}.transform.argument_map",
        )
        result_map = _type_map(
            transform.get("result_map"),
            f"{where}.transform.result_map",
        )
        if result_map is None:
            raise TraceError(f"{invocation_id}: transform needs result_map")
        try:
            mapped_arguments = (
                source["arguments"]
                if argument_map is None
                else tuple(argument_map[item] for item in source["arguments"])
            )
            mapped_result = result_map[source["result"]]
        except KeyError as missing:
            raise TraceError(
                f"{invocation_id}: type map has no row for {missing.args[0]}"
            ) from None
        if exposed["arguments"] != mapped_arguments:
            raise TraceError(
                f"{invocation_id}: exposed arguments are not MapPack(source, FA)"
            )
        if exposed["result"] != mapped_result:
            raise TraceError(
                f"{invocation_id}: exposed result is not FR(source result)"
            )

    if mode == "proven" and not subtype.is_subtype(
        exposed["result"],
        site["result"],
    ):
        raise TraceError(
            f"{invocation_id}: proven Site lacks exposed result fact"
        )

    parent = spec.get("parent_invocation_id")
    if parent is not None and not isinstance(parent, str):
        raise TraceError(f"{invocation_id}: parent_invocation_id must be string/null")
    parent_proceed_id = spec.get("parent_proceed_id")
    if parent is None:
        if parent_proceed_id is not None:
            raise TraceError(
                f"{invocation_id}: root invocation must not declare parent_proceed_id"
            )
    elif not isinstance(parent_proceed_id, str) or not parent_proceed_id:
        raise TraceError(
            f"{invocation_id}: nested invocation needs nonempty parent_proceed_id"
        )

    final = spec.get("target_final", False)
    if not isinstance(final, bool):
        raise TraceError(f"{invocation_id}: target_final must be boolean")

    expected_proceed_count = spec.get("expected_proceed_count", 0)
    if not isinstance(expected_proceed_count, int) or expected_proceed_count < 0:
        raise TraceError(
            f"{invocation_id}: expected_proceed_count must be nonnegative integer"
        )

    caller_bounds = _require_list(
        spec.get("caller_result_bounds", [exposed["result"]]),
        f"{where}.caller_result_bounds",
    )
    if not caller_bounds or any(
        not isinstance(item, str) or not item for item in caller_bounds
    ):
        raise TraceError(
            f"{invocation_id}: caller_result_bounds must be nonempty strings"
        )
    if not any(
        subtype.is_subtype(exposed["result"], bound) for bound in caller_bounds
    ):
        raise TraceError(
            f"{invocation_id}: selected exposed arm is outside semantic caller bounds"
        )
    if site["result"] not in subtype.types:
        raise TraceError(
            f"{invocation_id}: Site result is outside declared subtype universe"
        )

    representation_claim = spec.get("caller_representation_claim", "safe")
    if representation_claim not in ("safe", "exact"):
        raise TraceError(
            f"{invocation_id}: caller_representation_claim must be safe or exact"
        )
    if mode == "proven" and any(
        not subtype.is_subtype(bound, site["result"]) for bound in caller_bounds
    ):
        raise TraceError(
            f"{invocation_id}: concrete caller Result does not cover semantic bounds"
        )
    if representation_claim == "exact":
        if not subtype.complete_type_universe_declared:
            raise TraceError(
                f"{invocation_id}: exact caller Result claim needs nonempty type_universe"
            )
        for candidate in sorted(subtype.types):
            semantic_accepts = any(
                subtype.is_subtype(candidate, bound) for bound in caller_bounds
            )
            concrete_accepts = subtype.is_subtype(candidate, site["result"])
            if semantic_accepts != concrete_accepts:
                raise TraceError(
                    f"{invocation_id}: exact caller Result representation has mismatch at {candidate}"
                )

    return {
        "site": site,
        "site_mode": mode,
        "exposed_arm": exposed,
        "source_arm": source,
        "mapped": transform is not None,
        "exact_call": exact,
        "parent_invocation_id": parent,
        "parent_proceed_id": parent_proceed_id,
        "target_final": final,
        "expected_proceed_count": expected_proceed_count,
        "caller_result_bounds": tuple(caller_bounds),
        "caller_representation_claim": representation_claim,
    }


def _check_stack_links(
    calls: dict[str, dict[str, Any]],
    subtype: Subtyping,
) -> None:
    claimed_parent_proceeds: set[tuple[str, str]] = set()
    for invocation_id, spec in calls.items():
        parent_id = spec["parent_invocation_id"]
        if parent_id is None:
            continue
        if parent_id not in calls:
            raise TraceError(f"{invocation_id}: unknown parent {parent_id}")
        parent_source = _call_key(calls[parent_id]["source_arm"])
        if _call_key(spec["site"]) != parent_source:
            raise TraceError(
                f"{invocation_id}: inner Site is not parent source Arm"
            )
        if spec["site_mode"] != "proven":
            raise TraceError(
                f"{invocation_id}: nested invocation must be a proven site"
            )
        if not subtype.is_subtype(
            spec["exposed_arm"]["result"],
            parent_source["result"],
        ):
            raise TraceError(
                f"{invocation_id}: child exposed arm exceeds parent source Arm"
            )
        claim = (parent_id, spec["parent_proceed_id"])
        if claim in claimed_parent_proceeds:
            raise TraceError(
                f"{invocation_id}: parent Proceed already claimed by another child"
            )
        claimed_parent_proceeds.add(claim)


def _result_type(event: dict[str, Any], where: str) -> str:
    return _require_type(event.get("result_type"), f"{where}.result_type")


def _check_invocation(
    invocation_id: str,
    spec: dict[str, Any],
    invocation_events: list[dict[str, Any]],
    subtype: Subtyping,
) -> dict[str, Any]:
    ordered = sorted(invocation_events, key=lambda event: event["seq"])
    kinds = [event["kind"] for event in ordered]
    for kind in kinds:
        if kind not in LIFECYCLE_KINDS:
            raise TraceError(
                f"{invocation_id}: unknown lifecycle event kind {kind}"
            )

    enters = [event for event in ordered if event["kind"] == "interception_enter"]
    if len(enters) != 1 or not kinds or kinds[0] != "interception_enter":
        raise TraceError(
            f"{invocation_id}: every call must enter the handler exactly once, first"
        )
    returns = [event for event in ordered if event["kind"] == "handler_return"]
    if len(returns) != 1:
        raise TraceError(
            f"{invocation_id}: intercepted call must have one handler_return"
        )
    deliveries = [
        event
        for event in ordered
        if event["kind"] in ("deliver", "boundary_reject")
    ]
    if len(deliveries) != 1:
        raise TraceError(
            f"{invocation_id}: intercepted call must have one delivery outcome"
        )
    if kinds[-1] not in ("deliver", "boundary_reject"):
        raise TraceError(
            f"{invocation_id}: delivery must be the final lifecycle event"
        )
    if len(kinds) < 2 or kinds[-2] != "handler_return":
        raise TraceError(
            f"{invocation_id}: handler_return must immediately precede delivery"
        )

    enter = enters[0]
    if spec["parent_invocation_id"] is not None:
        _continuation_token_shape(
            enter.get("parent_continuation_token"),
            f"{invocation_id}.interception_enter.parent_continuation_token",
        )
    traced_site = _call_key(
        _key_shape(enter.get("site"), f"{invocation_id}.interception_enter.site")
    )
    traced_exposed = _key_shape(
        enter.get("exposed_arm"),
        f"{invocation_id}.interception_enter.exposed_arm",
        arm_id_required=True,
    )
    traced_source = _key_shape(
        enter.get("source_arm"),
        f"{invocation_id}.interception_enter.source_arm",
        arm_id_required=True,
    )
    traced_exact = _exact_call_shape(
        enter.get("exact_call"),
        f"{invocation_id}.interception_enter.exact_call",
    )
    if traced_site != _call_key(spec["site"]):
        raise TraceError(f"{invocation_id}: traced Site differs from manifest")
    if traced_exposed != spec["exposed_arm"]:
        raise TraceError(
            f"{invocation_id}: traced exposed arm differs from manifest"
        )
    if traced_source != spec["source_arm"]:
        raise TraceError(
            f"{invocation_id}: traced source arm differs from manifest provenance"
        )
    if traced_exact != spec["exact_call"]:
        raise TraceError(f"{invocation_id}: traced exact call differs from manifest")

    source = spec["source_arm"]
    proceeds = [event for event in ordered if event["kind"] == "proceed_select"]
    if len(proceeds) != spec["expected_proceed_count"]:
        raise TraceError(
            f"{invocation_id}: expected {spec['expected_proceed_count']} "
            f"Proceed selections, observed {len(proceeds)}"
        )
    proceed_tokens: dict[str, tuple[int, int, int, int]] = {}
    proceed_targets: dict[str, dict[str, Any]] = {}
    for event in proceeds:
        proceed_id = event.get("proceed_id")
        if not isinstance(proceed_id, str) or not proceed_id:
            raise TraceError(
                f"{invocation_id}: Proceed event needs nonempty proceed_id"
            )
        if proceed_id in proceed_tokens:
            raise TraceError(f"{invocation_id}: duplicate proceed_id")
        proceed_tokens[proceed_id] = _continuation_token_shape(
            event.get("continuation_token"),
            f"{invocation_id}.proceed_select.continuation_token",
        )
        target = _key_shape(
            event.get("target_arm"),
            f"{invocation_id}.proceed_select.target_arm",
            arm_id_required=True,
        )
        if target["selector"] != source["selector"]:
            raise TraceError(f"{invocation_id}: Proceed selector changed")
        if target["generic"] != source["generic"]:
            raise TraceError(f"{invocation_id}: Proceed generic changed")
        if not subtype.vector_leq(target["arguments"], source["arguments"]):
            raise TraceError(
                f"{invocation_id}: Proceed target arm does not refine source Arm arguments"
            )
        if not subtype.is_subtype(target["result"], source["result"]):
            raise TraceError(
                f"{invocation_id}: Proceed target result widens retained source Arm"
            )
        if "arguments" in event:
            arguments = tuple(
                _require_list(
                    event["arguments"],
                    f"{invocation_id}.proceed_select.arguments",
                )
            )
            if not subtype.vector_leq(arguments, source["arguments"]):
                raise TraceError(
                    f"{invocation_id}: Proceed arguments outside source Arm"
                )
            if not subtype.vector_leq(arguments, target["arguments"]):
                raise TraceError(
                    f"{invocation_id}: Proceed target arm does not admit its arguments"
                )
        proceed_targets[proceed_id] = target

    target_returns = [event for event in ordered if event["kind"] == "target_return"]
    returned_ids: list[Any] = []
    for event in target_returns:
        if event.get("return_to", "handler") != "handler":
            raise TraceError(
                f"{invocation_id}: direct target return to caller is not a ratified path"
            )
        proceed_id = event.get("proceed_id")
        returned_ids.append(proceed_id)
        expected_token = proceed_tokens.get(proceed_id)
        actual_token = _continuation_token_shape(
            event.get("continuation_token"),
            f"{invocation_id}.target_return.continuation_token",
        )
        if expected_token is not None and actual_token != expected_token:
            raise TraceError(
                f"{invocation_id}: target return continuation token differs from Proceed"
            )
    if len(returned_ids) != len(set(returned_ids)):
        raise TraceError(f"{invocation_id}: duplicate target_return for proceed_id")
    if set(returned_ids) != set(proceed_tokens):
        raise TraceError(f"{invocation_id}: Proceed/target-return lifecycle mismatch")
    for event in target_returns:
        proceed_id = event["proceed_id"]
        result_type = _result_type(event, f"{invocation_id}.target_return")
        if not subtype.is_subtype(result_type, proceed_targets[proceed_id]["result"]):
            raise TraceError(
                f"{invocation_id}: target return exceeds selected target Arm"
            )

    middle = ordered[1:-2]
    if [event["kind"] for event in middle] != [
        "proceed_select",
        "target_return",
    ] * (len(middle) // 2) or any(
        middle[index]["proceed_id"] != middle[index + 1]["proceed_id"]
        for index in range(0, len(middle) - 1, 2)
    ):
        raise TraceError(
            f"{invocation_id}: handler body must alternate Proceed and its target_return"
        )

    handler_result = _result_type(returns[0], f"{invocation_id}.handler_return")
    if not subtype.is_subtype(handler_result, spec["exposed_arm"]["result"]):
        raise TraceError(
            f"{invocation_id}: handler result exceeds selected exposed arm"
        )

    delivery = deliveries[0]
    delivered_result = _result_type(delivery, f"{invocation_id}.{delivery['kind']}")
    if delivered_result != handler_result:
        raise TraceError(
            f"{invocation_id}: delivered value differs from handler return"
        )
    within_site = subtype.is_subtype(delivered_result, spec["site"]["result"])
    check = delivery.get("check")
    if spec["site_mode"] == "proven":
        if delivery["kind"] == "boundary_reject":
            raise TraceError(f"{invocation_id}: proven site cannot boundary-reject")
        if check != "none":
            raise TraceError(
                f"{invocation_id}: proven delivery must be unchecked"
            )
        if not within_site:
            raise TraceError(
                f"{invocation_id}: proven delivery outside Site result"
            )
    else:
        if check != "site_result":
            raise TraceError(
                f"{invocation_id}: checked site delivery must run the boundary check"
            )
        if delivery["kind"] == "deliver" and not within_site:
            raise TraceError(
                f"{invocation_id}: checked delivery of value outside Site result"
            )
        if delivery["kind"] == "boundary_reject" and within_site:
            raise TraceError(
                f"{invocation_id}: boundary rejected a value inside Site result"
            )

    return {
        "ordered": ordered,
        "proceeds": proceeds,
        "target_returns": target_returns,
        "delivery": delivery,
    }


def validate(manifest: dict[str, Any], trace: dict[str, Any]) -> tuple[str, ...]:
    if manifest.get("schema_version") != SCHEMA_VERSION:
        raise TraceError(f"manifest schema_version must be {SCHEMA_VERSION}")
    if trace.get("schema_version") != SCHEMA_VERSION:
        raise TraceError(f"trace schema_version must be {SCHEMA_VERSION}")
    if manifest.get("template_only") is True:
        raise TraceError("manifest is still template_only")
    if trace.get("template_only") is True:
        raise TraceError("trace is still template_only")
    subtype = Subtyping(
        _require_list(manifest.get("subtype_pairs", []), "subtype_pairs"),
        _require_list(manifest.get("type_universe", []), "type_universe"),
    )
    raw_calls = _require_object(manifest.get("calls"), "calls")
    calls = {
        invocation_id: _check_manifest_call(
            invocation_id,
            _require_object(spec, f"calls.{invocation_id}"),
            subtype,
        )
        for invocation_id, spec in raw_calls.items()
    }
    _check_stack_links(calls, subtype)

    events = _require_list(trace.get("events"), "events")
    by_invocation: dict[str, list[dict[str, Any]]] = defaultdict(list)
    previous_seq: int | None = None
    for index, raw in enumerate(events):
        event = _require_object(raw, f"events[{index}]")
        seq = event.get("seq")
        if not isinstance(seq, int):
            raise TraceError(f"events[{index}].seq: expected integer")
        if previous_seq is not None and seq <= previous_seq:
            raise TraceError("trace sequence numbers must be strictly increasing")
        previous_seq = seq
        kind = event.get("kind")
        invocation_id = event.get("invocation_id")
        if not isinstance(kind, str) or not kind:
            raise TraceError(f"events[{index}].kind: expected string")
        if kind in FORBIDDEN_KINDS:
            raise TraceError(f"forbidden typed-path event: {kind}")
        if not isinstance(invocation_id, str) or invocation_id not in calls:
            raise TraceError(f"events[{index}]: unknown invocation_id")
        by_invocation[invocation_id].append(event)

    checked = {
        invocation_id: _check_invocation(
            invocation_id,
            spec,
            by_invocation.get(invocation_id, []),
            subtype,
        )
        for invocation_id, spec in calls.items()
    }

    # Cross-invocation stack timeline. A child invocation is the dynamic target
    # of exactly one parent Proceed. Its delivery must occur after that Proceed
    # selection and before the matching target_return that resumes the parent
    # handler, and the traced result type must agree on both sides.
    for invocation_id, spec in calls.items():
        parent_id = spec["parent_invocation_id"]
        if parent_id is None:
            continue
        parent_proceed_id = spec["parent_proceed_id"]
        parent = checked[parent_id]
        child = checked[invocation_id]

        parent_proceeds = [
            event
            for event in parent["proceeds"]
            if event.get("proceed_id") == parent_proceed_id
        ]
        if len(parent_proceeds) != 1:
            raise TraceError(
                f"{invocation_id}: parent_proceed_id does not name one parent Proceed"
            )
        parent_returns = [
            event
            for event in parent["target_returns"]
            if event.get("proceed_id") == parent_proceed_id
        ]
        if len(parent_returns) != 1:
            raise TraceError(
                f"{invocation_id}: parent Proceed lacks one matching resume return"
            )
        completion = child["delivery"]
        if completion["kind"] != "deliver":
            raise TraceError(
                f"{invocation_id}: child invocation lacks a delivered completion"
            )

        parent_proceed = parent_proceeds[0]
        parent_return = parent_returns[0]
        parent_token = _continuation_token_shape(
            parent_proceed.get("continuation_token"),
            f"{parent_id}.proceed_select.continuation_token",
        )
        child_entry = child["ordered"][0]
        child_parent_token = _continuation_token_shape(
            child_entry.get("parent_continuation_token"),
            f"{invocation_id}.parent_continuation_token",
        )
        if child_parent_token != parent_token:
            raise TraceError(
                f"{invocation_id}: child parent continuation token does not match parent Proceed"
            )
        if not (
            parent_proceed["seq"]
            < child_entry["seq"]
            <= completion["seq"]
            < parent_return["seq"]
        ):
            raise TraceError(
                f"{invocation_id}: child invocation is not nested inside parent Proceed"
            )
        if completion.get("result_type") != parent_return.get("result_type"):
            raise TraceError(
                f"{invocation_id}: child completion does not match parent resume result"
            )

    observations: list[str] = []
    for invocation_id, spec in calls.items():
        delivery = checked[invocation_id]["delivery"]
        observations.append(
            f"{invocation_id}:{spec['site_mode']}"
            + (":mapped" if spec["mapped"] else ":plain")
            + (":delivered" if delivery["kind"] == "deliver" else ":rejected")
            + f":proceed={len(checked[invocation_id]['proceeds'])}"
        )
    return tuple(observations)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("manifest", type=Path)
    parser.add_argument("trace", type=Path)
    args = parser.parse_args()

    try:
        observations = validate(_load(args.manifest), _load(args.trace))
    except (OSError, json.JSONDecodeError, TraceError) as error:
        print(f"FAIL: {error}")
        return 1

    print("PASS")
    for observation in observations:
        print(observation)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
