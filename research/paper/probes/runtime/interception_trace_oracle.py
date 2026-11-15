"""Offline oracle for typed-interception traces.

This checker is research infrastructure, not the Telos runtime.  It consumes an
independently reviewed manifest plus a serialized trace and verifies the
cross-layer invariants that a production correspondence experiment must expose.

Status: AUTHORED_NOT_RUN.  No command was executed while adding this file.
"""

from __future__ import annotations

import argparse
import json
from collections import defaultdict
from pathlib import Path
from typing import Any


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


def _key_shape(value: Any, where: str) -> dict[str, Any]:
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
    if not isinstance(obj["result"], str) or not obj["result"]:
        raise TraceError(f"{where}.result: expected nonempty string")
    return {
        "selector": obj["selector"],
        "generic": obj["generic"],
        "arguments": tuple(args),
        "result": obj["result"],
        **({"arm_id": obj["arm_id"]} if "arm_id" in obj else {}),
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


def _canonical_key(value: Any, where: str) -> dict[str, Any]:
    key = _key_shape(value, where)
    return {
        "selector": key["selector"],
        "generic": key["generic"],
        "arguments": key["arguments"],
        "result": key["result"],
    }


def _check_manifest_call(
    invocation_id: str,
    spec: dict[str, Any],
    subtype: Subtyping,
) -> dict[str, Any]:
    site = _key_shape(spec.get("site"), f"calls.{invocation_id}.site")
    arm = _key_shape(spec.get("arm"), f"calls.{invocation_id}.arm")
    exact = _exact_call_shape(
        spec.get("exact_call"),
        f"calls.{invocation_id}.exact_call",
    )
    entry_target_arm = _key_shape(
        spec.get("entry_target_arm"),
        f"calls.{invocation_id}.entry_target_arm",
    )
    if "arm_id" not in arm or not isinstance(arm["arm_id"], str):
        raise TraceError(f"calls.{invocation_id}.arm.arm_id: required")
    if site["selector"] != arm["selector"]:
        raise TraceError(f"{invocation_id}: Site/Arm selector mismatch")
    if site["selector"] != exact["selector"]:
        raise TraceError(f"{invocation_id}: Site/exact selector mismatch")
    if site["generic"] != arm["generic"] or site["generic"] != exact["generic"]:
        raise TraceError(f"{invocation_id}: generic descriptor mismatch")
    if not subtype.vector_leq(exact["arguments"], arm["arguments"]):
        raise TraceError(f"{invocation_id}: exact arguments outside Arm")
    if not subtype.vector_leq(exact["arguments"], site["arguments"]):
        raise TraceError(f"{invocation_id}: exact arguments outside Site")
    if not subtype.is_subtype(arm["result"], site["result"]):
        raise TraceError(f"{invocation_id}: Arm result does not refine Site")

    if "arm_id" not in entry_target_arm:
        raise TraceError(
            f"{invocation_id}: entry_target_arm.arm_id is required"
        )
    if entry_target_arm["selector"] != arm["selector"]:
        raise TraceError(
            f"{invocation_id}: entry target selector differs from retained Arm"
        )
    if entry_target_arm["generic"] != arm["generic"]:
        raise TraceError(
            f"{invocation_id}: entry target generic differs from retained Arm"
        )
    if not subtype.vector_leq(
        entry_target_arm["arguments"],
        arm["arguments"],
    ):
        raise TraceError(
            f"{invocation_id}: entry target arguments do not refine retained Arm"
        )
    if not subtype.vector_leq(
        exact["arguments"],
        entry_target_arm["arguments"],
    ):
        raise TraceError(
            f"{invocation_id}: exact arguments are outside entry target Arm"
        )
    if not subtype.is_subtype(
        entry_target_arm["result"],
        arm["result"],
    ):
        raise TraceError(
            f"{invocation_id}: entry target result widens retained Arm"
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
    handler_bound = spec.get("handler_result_bound", arm["result"])
    if not isinstance(handler_bound, str) or not handler_bound:
        raise TraceError(f"{invocation_id}: invalid handler_result_bound")

    handler_mode = spec.get("handler_mode", "ordinary")
    if handler_mode not in ("ordinary", "mapped"):
        raise TraceError(
            f"{invocation_id}: handler_mode must be ordinary or mapped"
        )

    caller_bounds = spec.get(
        "caller_result_bounds",
        [site["result"]],
    )
    caller_bounds = _require_list(
        caller_bounds,
        f"calls.{invocation_id}.caller_result_bounds",
    )
    if (
        not caller_bounds
        or any(
            not isinstance(item, str) or not item
            for item in caller_bounds
        )
    ):
        raise TraceError(
            f"{invocation_id}: caller_result_bounds must be nonempty strings"
        )

    caller_result_type = spec.get(
        "caller_result_type",
        site["result"],
    )
    if (
        not isinstance(caller_result_type, str)
        or not caller_result_type
    ):
        raise TraceError(
            f"{invocation_id}: caller_result_type must be nonempty string"
        )
    if caller_result_type not in subtype.types:
        raise TraceError(
            f"{invocation_id}: caller_result_type is outside declared subtype universe"
        )

    representation_claim = spec.get(
        "caller_representation_claim",
        "safe",
    )
    if representation_claim not in ("safe", "exact"):
        raise TraceError(
            f"{invocation_id}: caller_representation_claim must be safe or exact"
        )

    uncovered_caller_bounds = tuple(
        bound
        for bound in caller_bounds
        if not subtype.is_subtype(
            bound,
            caller_result_type,
        )
    )
    if uncovered_caller_bounds:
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
                subtype.is_subtype(candidate, bound)
                for bound in caller_bounds
            )
            concrete_accepts = subtype.is_subtype(
                candidate,
                caller_result_type,
            )
            if semantic_accepts != concrete_accepts:
                raise TraceError(
                    f"{invocation_id}: exact caller Result representation has mismatch at {candidate}"
                )

    rekey_arm = spec.get("rekey_arm")
    if handler_mode == "ordinary":
        if rekey_arm is not None:
            raise TraceError(
                f"{invocation_id}: ordinary handler must not declare rekey_arm"
            )
        if handler_bound != arm["result"]:
            raise TraceError(
                f"{invocation_id}: ordinary handler bound must equal Arm result"
            )
    else:
        rekey_arm = _key_shape(
            rekey_arm,
            f"calls.{invocation_id}.rekey_arm",
        )
        if "arm_id" not in rekey_arm:
            raise TraceError(
                f"{invocation_id}: mapped rekey_arm.arm_id is required"
            )
        if rekey_arm["selector"] != arm["selector"]:
            raise TraceError(
                f"{invocation_id}: Rekey selector differs from source Arm"
            )
        if rekey_arm["generic"] != arm["generic"]:
            raise TraceError(
                f"{invocation_id}: Rekey generic differs from source Arm"
            )
        if rekey_arm["arguments"] != arm["arguments"]:
            raise TraceError(
                f"{invocation_id}: Rekey arguments differ from source Arm"
            )
        if handler_bound != rekey_arm["result"]:
            raise TraceError(
                f"{invocation_id}: handler bound must equal rekeyed Arm result"
            )
        if final and rekey_arm["result"] != arm["result"]:
            raise TraceError(
                f"{invocation_id}: final mapped Arm must preserve result identity"
            )

    if not any(
        subtype.is_subtype(handler_bound, bound)
        for bound in caller_bounds
    ):
        raise TraceError(
            f"{invocation_id}: handler bound is outside caller result contract"
        )

    return {
        "site": site,
        "arm": arm,
        "entry_target_arm": entry_target_arm,
        "exact_call": exact,
        "parent_invocation_id": parent,
        "parent_proceed_id": parent_proceed_id,
        "target_final": final,
        "expected_proceed_count": expected_proceed_count,
        "handler_mode": handler_mode,
        "handler_result_bound": handler_bound,
        "caller_result_bounds": tuple(caller_bounds),
        "caller_result_type": caller_result_type,
        "caller_representation_claim": representation_claim,
        "rekey_arm": rekey_arm,
    }


def validate(manifest: dict[str, Any], trace: dict[str, Any]) -> tuple[str, ...]:
    if manifest.get("schema_version") != 2:
        raise TraceError("manifest schema_version must be 2")
    if trace.get("schema_version") != 2:
        raise TraceError("trace schema_version must be 2")
    if manifest.get("template_only") is True:
        raise TraceError("manifest is still template_only")
    if trace.get("template_only") is True:
        raise TraceError("trace is still template_only")
    subtype = Subtyping(
        _require_list(manifest.get("subtype_pairs", []), "subtype_pairs"),
        _require_list(
            manifest.get("type_universe", []),
            "type_universe",
        ),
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

    claimed_parent_proceeds: set[tuple[str, str]] = set()
    for invocation_id, spec in calls.items():
        parent_id = spec["parent_invocation_id"]
        if parent_id is None:
            continue
        if parent_id not in calls:
            raise TraceError(f"{invocation_id}: unknown parent {parent_id}")
        parent_arm = _canonical_key(
            calls[parent_id]["arm"],
            f"calls.{parent_id}.arm",
        )
        child_site = _canonical_key(
            spec["site"],
            f"calls.{invocation_id}.site",
        )
        if child_site != parent_arm:
            raise TraceError(
                f"{invocation_id}: inner Site is not parent selected Arm"
            )
        for bound in spec["caller_result_bounds"]:
            if not subtype.is_subtype(bound, parent_arm["result"]):
                raise TraceError(
                    f"{invocation_id}: child caller result exceeds parent source Arm"
                )
        claim = (parent_id, spec["parent_proceed_id"])
        if claim in claimed_parent_proceeds:
            raise TraceError(
                f"{invocation_id}: parent Proceed already claimed by another child"
            )
        claimed_parent_proceeds.add(claim)

    events = _require_list(trace.get("events"), "events")
    by_invocation: dict[str, list[dict[str, Any]]] = defaultdict(list)
    previous_seq: int | None = None
    forbidden_kinds = {
        "untyped_message_dispatch",
        "dynamic_result_cast",
        "forged_invocation",
    }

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
        if kind in forbidden_kinds:
            raise TraceError(f"forbidden typed-path event: {kind}")
        if not isinstance(invocation_id, str) or invocation_id not in calls:
            raise TraceError(f"events[{index}]: unknown invocation_id")
        by_invocation[invocation_id].append(event)

    observations: list[str] = []
    for invocation_id, spec in calls.items():
        invocation_events = by_invocation.get(invocation_id, [])
        enters = [
            e for e in invocation_events
            if e.get("kind") == "interception_enter"
        ]
        bypasses = [
            e for e in invocation_events
            if e.get("kind") == "final_bypass"
        ]
        rekeys = [
            e for e in invocation_events
            if e.get("kind") == "rekey"
        ]
        proceeds = [
            e for e in invocation_events
            if e.get("kind") == "proceed_select"
        ]
        target_returns = [
            e for e in invocation_events
            if e.get("kind") == "target_return"
        ]
        returns = [
            e for e in invocation_events
            if e.get("kind") == "handler_return"
        ]

        if spec["target_final"]:
            if len(bypasses) != 1 or enters or returns or proceeds:
                raise TraceError(
                    f"{invocation_id}: final target must bypass without handler/proceed"
                )
        else:
            if len(enters) != 1 or bypasses:
                raise TraceError(
                    f"{invocation_id}: interceptable target must enter exactly once"
                )
            if len(returns) != 1:
                raise TraceError(
                    f"{invocation_id}: intercepted call must have one handler_return"
                )

        if spec["handler_mode"] == "mapped" and not spec["target_final"]:
            if len(rekeys) != 1:
                raise TraceError(
                    f"{invocation_id}: mapped interception must trace one Rekey"
                )
        elif rekeys:
            raise TraceError(
                f"{invocation_id}: Rekey event is not valid for this call"
            )

        if len(proceeds) != spec["expected_proceed_count"]:
            raise TraceError(
                f"{invocation_id}: expected {spec['expected_proceed_count']} "
                f"Proceed selections, observed {len(proceeds)}"
            )

        proceed_ids = []
        proceed_tokens: dict[str, tuple[int, int, int, int]] = {}
        for event in proceeds:
            proceed_id = event.get("proceed_id")
            if not isinstance(proceed_id, str) or not proceed_id:
                raise TraceError(
                    f"{invocation_id}: Proceed event needs nonempty proceed_id"
                )
            token = _continuation_token_shape(
                event.get("continuation_token"),
                f"{invocation_id}.proceed_select.continuation_token",
            )
            proceed_ids.append(proceed_id)
            proceed_tokens[proceed_id] = token
        if len(set(proceed_ids)) != len(proceed_ids):
            raise TraceError(
                f"{invocation_id}: duplicate proceed_id"
            )

        for event in target_returns:
            if event.get("return_to") not in ("handler", "caller"):
                raise TraceError(
                    f"{invocation_id}: target_return return_to must be handler or caller"
                )
            if event.get("return_to") == "handler":
                proceed_id = event.get("proceed_id")
                expected_token = proceed_tokens.get(proceed_id)
                actual_token = _continuation_token_shape(
                    event.get("continuation_token"),
                    f"{invocation_id}.target_return.continuation_token",
                )
                if expected_token is not None and actual_token != expected_token:
                    raise TraceError(
                        f"{invocation_id}: target return continuation token differs from Proceed"
                    )

        handler_target_returns = [
            event
            for event in target_returns
            if event.get("return_to") == "handler"
        ]
        handler_return_ids = [
            event.get("proceed_id")
            for event in handler_target_returns
        ]
        if len(handler_return_ids) != len(set(handler_return_ids)):
            raise TraceError(
                f"{invocation_id}: duplicate target_return for proceed_id"
            )
        proceed_returns = {
            event.get("proceed_id"): event
            for event in handler_target_returns
        }
        if set(proceed_returns) != set(proceed_ids):
            raise TraceError(
                f"{invocation_id}: Proceed/target-return lifecycle mismatch"
            )

        caller_target_returns = [
            event
            for event in target_returns
            if event.get("return_to") == "caller"
        ]
        if spec["target_final"]:
            if len(caller_target_returns) != 1:
                raise TraceError(
                    f"{invocation_id}: final bypass needs one target return to caller"
                )
        elif caller_target_returns:
            raise TraceError(
                f"{invocation_id}: intercepted call cannot direct-return target to caller"
            )

        ordered = sorted(invocation_events, key=lambda event: event["seq"])
        kinds = [event["kind"] for event in ordered]
        if spec["target_final"]:
            if not kinds or kinds[0] != "final_bypass":
                raise TraceError(
                    f"{invocation_id}: final_bypass must be first lifecycle event"
                )
        else:
            if not kinds or kinds[0] != "interception_enter":
                raise TraceError(
                    f"{invocation_id}: interception_enter must be first lifecycle event"
                )
            if kinds[-1] != "handler_return":
                raise TraceError(
                    f"{invocation_id}: handler_return must be final lifecycle event"
                )

        for event in enters + bypasses:
            if spec["parent_invocation_id"] is not None:
                _continuation_token_shape(
                    event.get("parent_continuation_token"),
                    f"{invocation_id}.{event.get('kind')}.parent_continuation_token",
                )
            site = _canonical_key(
                event.get("site"),
                f"{invocation_id}.{event.get('kind')}.site",
            )
            arm = _key_shape(
                event.get("arm"),
                f"{invocation_id}.{event.get('kind')}.arm",
            )
            exact = _exact_call_shape(
                event.get("exact_call"),
                f"{invocation_id}.{event.get('kind')}.exact_call",
            )
            if site != _canonical_key(spec["site"], "expected.site"):
                raise TraceError(f"{invocation_id}: traced Site differs from manifest")
            if arm != spec["arm"]:
                raise TraceError(f"{invocation_id}: traced Arm differs from manifest")
            if exact != spec["exact_call"]:
                raise TraceError(
                    f"{invocation_id}: traced exact call differs from manifest"
                )
            entry_target = _key_shape(
                event.get("entry_target_arm"),
                f"{invocation_id}.{event.get('kind')}.entry_target_arm",
            )
            if entry_target != spec["entry_target_arm"]:
                raise TraceError(
                    f"{invocation_id}: traced entry target differs from manifest"
                )

        for event in rekeys:
            target = _key_shape(
                event.get("target_arm"),
                f"{invocation_id}.rekey.target_arm",
            )
            if target != spec["rekey_arm"]:
                raise TraceError(
                    f"{invocation_id}: traced Rekey differs from manifest"
                )
            if event.get("source_arm_id") != spec["arm"]["arm_id"]:
                raise TraceError(
                    f"{invocation_id}: Rekey source arm identity mismatch"
                )

        proceed_targets: dict[str, dict[str, Any]] = {}
        for event in proceeds:
            target = _key_shape(
                event.get("target_arm"),
                f"{invocation_id}.proceed_select.target_arm",
            )
            if "arm_id" not in target:
                raise TraceError(f"{invocation_id}: Proceed target arm_id missing")
            if target["selector"] != spec["arm"]["selector"]:
                raise TraceError(f"{invocation_id}: Proceed selector changed")
            if target["generic"] != spec["arm"]["generic"]:
                raise TraceError(f"{invocation_id}: Proceed generic changed")
            if not subtype.vector_leq(
                target["arguments"],
                spec["arm"]["arguments"],
            ):
                raise TraceError(
                    f"{invocation_id}: Proceed target arm does not refine Arm arguments"
                )
            if not subtype.is_subtype(
                target["result"],
                spec["arm"]["result"],
            ):
                raise TraceError(
                    f"{invocation_id}: Proceed target result widens retained Arm"
                )
            proceed_targets[event["proceed_id"]] = target

        for proceed_id, event in proceed_returns.items():
            result_type = event.get("result_type")
            if not isinstance(result_type, str) or not result_type:
                raise TraceError(
                    f"{invocation_id}: target_return result_type missing"
                )
            target = proceed_targets[proceed_id]
            if not subtype.is_subtype(
                result_type,
                target["result"],
            ):
                raise TraceError(
                    f"{invocation_id}: target return exceeds selected target Arm"
                )

        for event in caller_target_returns:
            result_type = event.get("result_type")
            if not isinstance(result_type, str) or not result_type:
                raise TraceError(
                    f"{invocation_id}: direct target_return result_type missing"
                )
            if not subtype.is_subtype(
                result_type,
                spec["entry_target_arm"]["result"],
            ):
                raise TraceError(
                    f"{invocation_id}: direct target return exceeds entry target Arm"
                )
            if not any(
                subtype.is_subtype(result_type, bound)
                for bound in spec["caller_result_bounds"]
            ):
                raise TraceError(
                    f"{invocation_id}: direct target return exceeds caller contract"
                )

        for event in returns:
            result_type = event.get("result_type")
            if not isinstance(result_type, str) or not result_type:
                raise TraceError(f"{invocation_id}: handler_return result_type missing")
            if not subtype.is_subtype(
                result_type,
                spec["handler_result_bound"],
            ):
                raise TraceError(
                    f"{invocation_id}: handler result exceeds typed bound"
                )
            if not any(
                subtype.is_subtype(result_type, bound)
                for bound in spec["caller_result_bounds"]
            ):
                raise TraceError(
                    f"{invocation_id}: handler result exceeds caller contract"
                )

        observations.append(
            f"{invocation_id}:"
            + ("final-bypass" if spec["target_final"] else "intercepted")
            + f":proceed={len(proceeds)}"
        )

    # Cross-invocation stack timeline. A child invocation is the dynamic target
    # of exactly one parent Proceed. Its caller-visible completion must occur
    # after that Proceed selection and before the matching target_return that
    # resumes the parent handler. The traced dynamic result type must agree on
    # both sides of that boundary.
    for invocation_id, spec in calls.items():
        parent_id = spec["parent_invocation_id"]
        if parent_id is None:
            continue

        parent_proceed_id = spec["parent_proceed_id"]
        parent_events = by_invocation.get(parent_id, [])
        child_events = by_invocation.get(invocation_id, [])

        parent_proceeds = [
            event
            for event in parent_events
            if event.get("kind") == "proceed_select"
            and event.get("proceed_id") == parent_proceed_id
        ]
        if len(parent_proceeds) != 1:
            raise TraceError(
                f"{invocation_id}: parent_proceed_id does not name one parent Proceed"
            )

        parent_returns = [
            event
            for event in parent_events
            if event.get("kind") == "target_return"
            and event.get("return_to") == "handler"
            and event.get("proceed_id") == parent_proceed_id
        ]
        if len(parent_returns) != 1:
            raise TraceError(
                f"{invocation_id}: parent Proceed lacks one matching resume return"
            )

        if spec["target_final"]:
            completions = [
                event
                for event in child_events
                if event.get("kind") == "target_return"
                and event.get("return_to") == "caller"
            ]
        else:
            completions = [
                event
                for event in child_events
                if event.get("kind") == "handler_return"
            ]
        if len(completions) != 1:
            raise TraceError(
                f"{invocation_id}: child invocation lacks one caller-visible completion"
            )

        first_child_seq = min(
            event["seq"]
            for event in child_events
        )
        completion = completions[0]
        parent_proceed = parent_proceeds[0]
        parent_return = parent_returns[0]
        parent_token = _continuation_token_shape(
            parent_proceed.get("continuation_token"),
            f"{parent_id}.proceed_select.continuation_token",
        )
        parent_return_token = _continuation_token_shape(
            parent_return.get("continuation_token"),
            f"{parent_id}.target_return.continuation_token",
        )
        if parent_return_token != parent_token:
            raise TraceError(
                f"{invocation_id}: parent resume continuation token differs from parent Proceed"
            )
        child_entry = min(
            child_events,
            key=lambda event: event["seq"],
        )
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
            < first_child_seq
            <= completion["seq"]
            < parent_return["seq"]
        ):
            raise TraceError(
                f"{invocation_id}: child invocation is not nested inside parent Proceed"
            )

        child_result = completion.get("result_type")
        parent_result = parent_return.get("result_type")
        if child_result != parent_result:
            raise TraceError(
                f"{invocation_id}: child completion does not match parent resume result"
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
