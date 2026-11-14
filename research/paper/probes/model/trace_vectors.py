"""Generate a mixed-world trace document from the executable reference machine.

The resulting JSON matches the schema consumed by
`research/paper/probes/runtime/trace_oracle.py`. This is a correspondence
control between two research artifacts, not independent evidence about Telos:
the trace is generated from the Python model itself.

Authored for local execution; not run in this continuation.
"""

from __future__ import annotations

import json
import sys

from .machine import (
    Captured,
    Evaluate,
    Returned,
    StepKind,
    is_terminal,
    program_step,
    publication_step,
)
from .scenarios import build_paper_scenario


def _step(configuration, expected_label):
    result = program_step(configuration)
    if result.kind is not StepKind.STEPPED:
        raise AssertionError(
            f"expected step {expected_label!r}, got {result.kind.value}: "
            f"{result.reasons}"
        )
    if result.label != expected_label:
        raise AssertionError(
            f"expected label {expected_label!r}, got {result.label!r}"
        )
    return result.configuration


def _query_manifest(world, call):
    row = world.resolved.row_for_exact(call)
    if row is None:
        raise AssertionError("trace call is absent from projected world")
    return {
        "arm": row.binding.arm_id,
        "body": row.binding.body_id,
        "result_tags": [row.binding.result],
    }


def paper_trace_document() -> dict[str, object]:
    scenario = build_paper_scenario()
    configuration = scenario.initial_configuration
    initial_world = configuration.root.current

    events: list[dict[str, object]] = [
        {
            "event": "enter",
            "call": "report-frame",
            "code": scenario.old_caller.code_id,
            "digest": scenario.old_caller.body_digest,
        }
    ]

    configuration = _step(configuration, "let")

    events.append(
        {
            "event": "operands",
            "send": "s0",
            "call": "report-frame",
            "query": "describe(Dog)",
            "site": "describe-site",
        }
    )
    configuration = _step(configuration, "capture")
    if not isinstance(configuration.control, Captured):
        raise AssertionError("first send did not produce a captured lease")
    first_lease = configuration.control.lease
    events.append(
        {
            "event": "capture",
            "send": "s0",
            "world": first_lease.world.resolved.world_id,
        }
    )
    events.append(
        {
            "event": "lookup",
            "send": "s0",
            "world": first_lease.world.resolved.world_id,
        }
    )

    published = publication_step(
        configuration,
        scenario.safe_candidate,
        scenario.safe_metadata,
        new_bodies=scenario.safe_new_bodies,
        new_registrations=scenario.safe_new_registrations,
    )
    if not published.decision.accepted:
        raise AssertionError(
            "safe trace publication rejected: "
            + ",".join(published.decision.reasons)
        )
    configuration = published.configuration
    events.append(
        {
            "event": "publish",
            "world": configuration.root.current.resolved.world_id,
        }
    )

    first_row = first_lease.world.resolved.row_for_exact(
        first_lease.exact_call
    )
    if first_row is None:
        raise AssertionError("captured W0 row disappeared")
    events.append(
        {
            "event": "applicability",
            "send": "s0",
            "world": first_lease.world.resolved.world_id,
        }
    )
    events.append(
        {
            "event": "select",
            "send": "s0",
            "world": first_lease.world.resolved.world_id,
            "arm": first_row.binding.arm_id,
        }
    )
    events.append(
        {
            "event": "bind",
            "send": "s0",
            "world": first_lease.world.resolved.world_id,
            "body": first_row.binding.body_id,
        }
    )

    configuration = _step(configuration, "invoke")
    if not isinstance(configuration.control, Evaluate):
        raise AssertionError("first invocation did not enter a body")
    if configuration.control.owner_body_id != first_row.binding.body_id:
        raise AssertionError("first invocation disagrees with captured binding")

    configuration = _step(configuration, "return")
    if not isinstance(configuration.control, Returned):
        raise AssertionError("first body did not return")
    events.append(
        {
            "event": "return",
            "send": "s0",
            "result_tag": configuration.control.value.type_id,
        }
    )
    configuration = _step(configuration, "return-to-caller")
    configuration = _step(configuration, "resume-let")

    events.append(
        {
            "event": "operands",
            "send": "s1",
            "call": "report-frame",
            "query": "describe(Dog)",
            "site": "describe-site",
        }
    )
    configuration = _step(configuration, "capture")
    if not isinstance(configuration.control, Captured):
        raise AssertionError("second send did not produce a captured lease")
    second_lease = configuration.control.lease
    events.append(
        {
            "event": "capture",
            "send": "s1",
            "world": second_lease.world.resolved.world_id,
        }
    )
    events.append(
        {
            "event": "lookup",
            "send": "s1",
            "world": second_lease.world.resolved.world_id,
        }
    )

    second_row = second_lease.world.resolved.row_for_exact(
        second_lease.exact_call
    )
    if second_row is None:
        raise AssertionError("captured W1 row is missing")
    events.append(
        {
            "event": "applicability",
            "send": "s1",
            "world": second_lease.world.resolved.world_id,
        }
    )
    events.append(
        {
            "event": "select",
            "send": "s1",
            "world": second_lease.world.resolved.world_id,
            "arm": second_row.binding.arm_id,
        }
    )
    events.append(
        {
            "event": "bind",
            "send": "s1",
            "world": second_lease.world.resolved.world_id,
            "body": second_row.binding.body_id,
        }
    )

    configuration = _step(configuration, "invoke")
    if not isinstance(configuration.control, Evaluate):
        raise AssertionError("second invocation did not enter a body")
    if configuration.control.owner_body_id != second_row.binding.body_id:
        raise AssertionError("second invocation disagrees with captured binding")

    configuration = _step(configuration, "return")
    if not isinstance(configuration.control, Returned):
        raise AssertionError("second body did not return")
    events.append(
        {
            "event": "return",
            "send": "s1",
            "result_tag": configuration.control.value.type_id,
        }
    )
    configuration = _step(configuration, "return-to-caller")
    if not is_terminal(configuration):
        raise AssertionError("paper trace did not terminate")

    rejected = publication_step(
        configuration,
        scenario.widening_candidate,
        scenario.widening_metadata,
        new_bodies=scenario.widening_new_bodies,
        new_registrations=scenario.widening_new_registrations,
    )
    if rejected.decision.accepted:
        raise AssertionError("widening trace publication unexpectedly accepted")
    events.append(
        {
            "event": "reject",
            "world": scenario.widening_candidate.world_id,
        }
    )
    events.append(
        {
            "event": "exit",
            "call": "report-frame",
        }
    )

    for seq, event in enumerate(events):
        event["seq"] = seq

    first_query = _query_manifest(
        initial_world,
        first_lease.exact_call,
    )
    second_query = _query_manifest(
        configuration.root.current,
        second_lease.exact_call,
    )

    return {
        "schema": 1,
        "complete": True,
        "initial_world": initial_world.resolved.world_id,
        "code": {
            scenario.old_caller.code_id: scenario.old_caller.body_digest,
        },
        "contracts": {
            scenario.old_caller.code_id: {
                "describe-site": {
                    "query": "describe(Dog)",
                    # The trace oracle works with finite exact result tags rather
                    # than a subtype relation, so enumerate the exact tags below
                    # the caller's static Text result bound used in this fixture.
                    "allowed_results": ["Text", "DogText"],
                }
            }
        },
        "worlds": {
            initial_world.resolved.world_id: {
                "admissible": True,
                "queries": {
                    "describe(Dog)": first_query,
                },
            },
            configuration.root.current.resolved.world_id: {
                "admissible": True,
                "queries": {
                    "describe(Dog)": second_query,
                },
            },
            scenario.widening_candidate.world_id: {
                "admissible": False,
                "queries": {},
            },
        },
        "events": events,
    }


def main() -> int:
    print(json.dumps(paper_trace_document(), sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
