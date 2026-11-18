"""Controls for the schema-3 typed-interception trace oracle.

``InterceptionTraceOracleTests`` mutate one hand-reviewed fixture.
``ModelDifferentialTests`` serialize runs of the reference mediation machine
(``model/interception_machine.py``) and its mutants into oracle traces: every
ratified run must validate and every mutant run must be rejected.
"""

import copy
import unittest

from model.core import CallCert, DispatchKey
from model.interception import FinalityIndex, SiteMode
from model.interception_examples import canonical_site_only_counterexample
from model.interception_machine import (
    RATIFIED_RULES,
    BoundaryRejectedState,
    ContinuationRule,
    DeliveredState,
    HandlerBoundRule,
    HandlerProgram,
    HandlerState,
    MachineRules,
    MachineSpec,
    Proceed,
    ReturnLast,
    ReturnType,
    ReturnedState,
    StubState,
    TargetState,
    build_event,
    step,
)

from .interception_trace_oracle import TraceError, validate


def token(ordinal=1):
    return {
        "fiber_seq": 1,
        "frame_index": 7,
        "generation": 42,
        "ordinal": ordinal,
    }


def fixture():
    outer_source = {
        "arm_id": "add-expr",
        "selector": "add",
        "generic": "G:Expr",
        "arguments": ["Expr"],
        "result": "ExprId",
    }
    manifest = {
        "schema_version": 3,
        "template_only": False,
        "type_universe": [
            "Builder",
            "Node",
            "Expr",
            "Result",
            "ExprId",
            "WrappedResult",
            "WrappedExprId",
        ],
        "subtype_pairs": [
            ["Expr", "Node"],
            ["ExprId", "Result"],
            ["WrappedExprId", "WrappedResult"],
        ],
        "calls": {
            "outer": {
                "site": {
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Node"],
                    "result": "WrappedResult",
                },
                "site_mode": "proven",
                "exposed_arm": {
                    "arm_id": "add-expr@exposed",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "WrappedExprId",
                },
                "source_arm": outer_source,
                "transform": {
                    "argument_map": None,
                    "result_map": [
                        ["Result", "WrappedResult"],
                        ["ExprId", "WrappedExprId"],
                    ],
                },
                "exact_call": {
                    "receiver": "Builder",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                },
                "parent_invocation_id": None,
                "parent_proceed_id": None,
                "expected_proceed_count": 1,
                "caller_result_bounds": ["WrappedResult"],
                "caller_representation_claim": "safe",
            },
            "inner": {
                "site": {
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "ExprId",
                },
                "site_mode": "proven",
                "exposed_arm": {
                    "arm_id": "add-expr-inner",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "ExprId",
                },
                "source_arm": {
                    "arm_id": "add-expr-inner",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "ExprId",
                },
                "transform": None,
                "exact_call": {
                    "receiver": "Builder",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                },
                "parent_invocation_id": "outer",
                "parent_proceed_id": "outer-p1",
                "expected_proceed_count": 0,
                "caller_result_bounds": ["ExprId"],
                "caller_representation_claim": "exact",
            },
        },
    }
    calls = manifest["calls"]
    trace = {
        "schema_version": 3,
        "events": [
            {
                "seq": 1,
                "kind": "interception_enter",
                "invocation_id": "outer",
                "site": calls["outer"]["site"],
                "exposed_arm": calls["outer"]["exposed_arm"],
                "source_arm": calls["outer"]["source_arm"],
                "exact_call": calls["outer"]["exact_call"],
            },
            {
                "seq": 2,
                "kind": "proceed_select",
                "invocation_id": "outer",
                "proceed_id": "outer-p1",
                "continuation_token": token(),
                "arguments": ["Expr"],
                "target_arm": {
                    "arm_id": "target-expr",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "ExprId",
                },
            },
            {
                "seq": 3,
                "kind": "interception_enter",
                "invocation_id": "inner",
                "parent_continuation_token": token(),
                "site": calls["inner"]["site"],
                "exposed_arm": calls["inner"]["exposed_arm"],
                "source_arm": calls["inner"]["source_arm"],
                "exact_call": calls["inner"]["exact_call"],
            },
            {
                "seq": 4,
                "kind": "handler_return",
                "invocation_id": "inner",
                "result_type": "ExprId",
            },
            {
                "seq": 5,
                "kind": "deliver",
                "invocation_id": "inner",
                "check": "none",
                "result_type": "ExprId",
            },
            {
                "seq": 6,
                "kind": "target_return",
                "invocation_id": "outer",
                "proceed_id": "outer-p1",
                "continuation_token": token(),
                "result_type": "ExprId",
            },
            {
                "seq": 7,
                "kind": "handler_return",
                "invocation_id": "outer",
                "result_type": "WrappedExprId",
            },
            {
                "seq": 8,
                "kind": "deliver",
                "invocation_id": "outer",
                "check": "none",
                "result_type": "WrappedExprId",
            },
        ],
    }
    return copy.deepcopy(manifest), copy.deepcopy(trace)


def renumber(trace):
    for index, event in enumerate(trace["events"], start=1):
        event["seq"] = index


def single_checked_call(result_type, kind):
    """A root checked plain call whose site claims ExprId for a Node domain."""

    manifest, _ = fixture()
    call = manifest["calls"]["outer"]
    call.update(
        {
            "site": {
                "selector": "add",
                "generic": "G:Expr",
                "arguments": ["Node"],
                "result": "ExprId",
            },
            "site_mode": "checked",
            "exposed_arm": {
                "arm_id": "add-node",
                "selector": "add",
                "generic": "G:Expr",
                "arguments": ["Node"],
                "result": "Result",
            },
            "source_arm": {
                "arm_id": "add-node",
                "selector": "add",
                "generic": "G:Expr",
                "arguments": ["Node"],
                "result": "Result",
            },
            "transform": None,
            "exact_call": {
                "receiver": "Builder",
                "selector": "add",
                "generic": "G:Expr",
                "arguments": ["Node"],
            },
            "expected_proceed_count": 0,
            "caller_result_bounds": ["Result"],
        }
    )
    manifest["calls"] = {"outer": call}
    trace = {
        "schema_version": 3,
        "events": [
            {
                "seq": 1,
                "kind": "interception_enter",
                "invocation_id": "outer",
                "site": call["site"],
                "exposed_arm": call["exposed_arm"],
                "source_arm": call["source_arm"],
                "exact_call": call["exact_call"],
            },
            {
                "seq": 2,
                "kind": "handler_return",
                "invocation_id": "outer",
                "result_type": result_type,
            },
            {
                "seq": 3,
                "kind": kind,
                "invocation_id": "outer",
                "check": "site_result",
                "result_type": result_type,
            },
        ],
    }
    return manifest, trace


class InterceptionTraceOracleTests(unittest.TestCase):
    def test_valid_mapped_outer_and_plain_inner_trace(self):
        manifest, trace = fixture()
        self.assertEqual(
            validate(manifest, trace),
            (
                "outer:proven:mapped:delivered:proceed=1",
                "inner:proven:plain:delivered:proceed=0",
            ),
        )

    def test_pre_ratification_manifest_fields_are_refused(self):
        for field, value in (
            ("rekey_arm", None),
            ("entry_target_arm", {}),
            ("handler_mode", "mapped"),
            ("handler_result_bound", "WrappedExprId"),
            ("arm", {}),
        ):
            manifest, trace = fixture()
            manifest["calls"]["outer"][field] = value
            with self.subTest(field=field):
                with self.assertRaisesRegex(TraceError, "pre-ratification field"):
                    validate(manifest, trace)

    def test_schema_2_is_refused(self):
        manifest, trace = fixture()
        manifest["schema_version"] = 2
        with self.assertRaisesRegex(TraceError, "schema_version must be 3"):
            validate(manifest, trace)

    def test_exposed_result_must_be_fr_of_source_result(self):
        manifest, trace = fixture()
        manifest["calls"]["outer"]["exposed_arm"]["result"] = "WrappedResult"
        with self.assertRaisesRegex(TraceError, "not FR\\(source result\\)"):
            validate(manifest, trace)

    def test_exposed_arguments_must_be_mapped_source_arguments(self):
        manifest, trace = fixture()
        manifest["type_universe"].append("ThunkExpr")
        manifest["calls"]["outer"]["transform"]["argument_map"] = [
            ["Expr", "ThunkExpr"]
        ]
        with self.assertRaisesRegex(TraceError, "MapPack\\(source, FA\\)"):
            validate(manifest, trace)

    def test_plain_interception_exposed_arm_is_source_arm(self):
        manifest, trace = fixture()
        manifest["calls"]["inner"]["source_arm"]["arm_id"] = "other"
        with self.assertRaisesRegex(TraceError, "exposed arm must be the source arm"):
            validate(manifest, trace)

    def test_traced_source_arm_must_match_manifest_provenance(self):
        manifest, trace = fixture()
        trace["events"][0]["source_arm"] = dict(
            trace["events"][0]["source_arm"],
            arm_id="add-node",
        )
        with self.assertRaisesRegex(TraceError, "differs from manifest provenance"):
            validate(manifest, trace)

    def test_proven_site_needs_exposed_result_fact(self):
        manifest, trace = fixture()
        manifest["calls"]["outer"]["site"]["result"] = "Result"
        with self.assertRaisesRegex(TraceError, "lacks exposed result fact"):
            validate(manifest, trace)

    def test_site_exposed_generic_mismatch_is_rejected(self):
        manifest, trace = fixture()
        manifest["calls"]["outer"]["exposed_arm"]["generic"] = "G:Other"
        with self.assertRaisesRegex(TraceError, "generic descriptor mismatch"):
            validate(manifest, trace)

    def test_exact_arguments_must_be_inside_exposed_arm(self):
        manifest, trace = fixture()
        manifest["calls"]["outer"]["exact_call"]["arguments"] = ["Node"]
        with self.assertRaisesRegex(TraceError, "outside exposed arm"):
            validate(manifest, trace)

    def test_nested_invocation_requires_parent_proceed_id(self):
        manifest, trace = fixture()
        manifest["calls"]["inner"]["parent_proceed_id"] = None
        with self.assertRaisesRegex(TraceError, "needs nonempty parent_proceed_id"):
            validate(manifest, trace)

    def test_inner_site_must_be_parent_source_arm(self):
        manifest, trace = fixture()
        # A proven but broader inner Site (add(Expr) -> Result) is not the
        # enclosing retained source arm (add(Expr) -> ExprId).
        manifest["calls"]["inner"]["site"]["result"] = "Result"
        manifest["calls"]["inner"]["caller_representation_claim"] = "safe"
        trace["events"][2]["site"] = manifest["calls"]["inner"]["site"]
        with self.assertRaisesRegex(TraceError, "inner Site is not parent source Arm"):
            validate(manifest, trace)

    def test_nested_invocation_must_be_proven(self):
        manifest, trace = fixture()
        manifest["calls"]["inner"]["site_mode"] = "checked"
        with self.assertRaisesRegex(TraceError, "must be a proven site"):
            validate(manifest, trace)

    def test_child_mapping_cannot_be_proven_below_parent_source_arm(self):
        manifest, trace = fixture()
        child = manifest["calls"]["inner"]
        child["exposed_arm"]["result"] = "WrappedExprId"
        child["exposed_arm"]["arm_id"] = "add-expr-inner@exposed"
        child["transform"] = {
            "argument_map": None,
            "result_map": [["ExprId", "WrappedExprId"]],
        }
        child["caller_result_bounds"] = ["WrappedExprId"]
        child["caller_representation_claim"] = "safe"
        with self.assertRaisesRegex(TraceError, "lacks exposed result fact"):
            validate(manifest, trace)

    def test_child_parent_continuation_token_must_match_parent_proceed(self):
        manifest, trace = fixture()
        trace["events"][2]["parent_continuation_token"]["ordinal"] = 2
        with self.assertRaisesRegex(
            TraceError,
            "child parent continuation token does not match parent Proceed",
        ):
            validate(manifest, trace)

    def test_parent_resume_continuation_token_must_match_proceed(self):
        manifest, trace = fixture()
        trace["events"][5]["continuation_token"]["generation"] = 99
        with self.assertRaisesRegex(
            TraceError,
            "target return continuation token differs from Proceed",
        ):
            validate(manifest, trace)

    def test_proceed_requires_runtime_continuation_token(self):
        manifest, trace = fixture()
        del trace["events"][1]["continuation_token"]
        with self.assertRaisesRegex(TraceError, "expected object"):
            validate(manifest, trace)

    def test_child_completion_must_equal_parent_resume_result_type(self):
        manifest, trace = fixture()
        manifest["type_universe"].append("NarrowExprId")
        manifest["subtype_pairs"].append(["NarrowExprId", "ExprId"])
        trace["events"][3]["result_type"] = "NarrowExprId"
        trace["events"][4]["result_type"] = "NarrowExprId"
        with self.assertRaisesRegex(
            TraceError,
            "child completion does not match parent resume result",
        ):
            validate(manifest, trace)

    def test_child_lifecycle_must_be_nested_inside_parent_proceed(self):
        manifest, trace = fixture()
        events = trace["events"]
        trace["events"] = [
            events[0],
            events[1],
            events[5],
            events[2],
            events[3],
            events[4],
            events[6],
            events[7],
        ]
        renumber(trace)
        with self.assertRaisesRegex(TraceError, "not nested inside parent Proceed"):
            validate(manifest, trace)

    def test_proceed_result_widening_is_rejected(self):
        manifest, trace = fixture()
        trace["events"][1]["target_arm"]["result"] = "Result"
        with self.assertRaisesRegex(TraceError, "widens retained source Arm"):
            validate(manifest, trace)

    def test_proceed_arguments_must_be_inside_source_arm(self):
        manifest, trace = fixture()
        trace["events"][1]["arguments"] = ["Node"]
        with self.assertRaisesRegex(TraceError, "Proceed arguments outside source Arm"):
            validate(manifest, trace)

    def test_target_return_must_fit_selected_proceed_arm(self):
        manifest, trace = fixture()
        trace["events"][5]["result_type"] = "Result"
        with self.assertRaisesRegex(TraceError, "target return exceeds"):
            validate(manifest, trace)

    def test_proceed_requires_matching_target_return(self):
        manifest, trace = fixture()
        trace["events"] = [
            event for event in trace["events"] if event["kind"] != "target_return"
        ]
        renumber(trace)
        with self.assertRaisesRegex(TraceError, "lifecycle mismatch"):
            validate(manifest, trace)

    def test_handler_result_is_bounded_by_exposed_arm(self):
        manifest, trace = fixture()
        trace["events"][6]["result_type"] = "WrappedResult"
        trace["events"][7]["result_type"] = "WrappedResult"
        with self.assertRaisesRegex(TraceError, "exceeds selected exposed arm"):
            validate(manifest, trace)

    def test_delivery_must_be_last_and_follow_handler_return(self):
        manifest, trace = fixture()
        trace["events"][6], trace["events"][7] = (
            trace["events"][7],
            trace["events"][6],
        )
        renumber(trace)
        with self.assertRaisesRegex(TraceError, "delivery must be the final"):
            validate(manifest, trace)

    def test_unknown_lifecycle_event_is_rejected(self):
        manifest, trace = fixture()
        trace["events"].append(
            {"seq": 9, "kind": "post_handler_marker", "invocation_id": "outer"}
        )
        with self.assertRaisesRegex(TraceError, "unknown lifecycle event kind"):
            validate(manifest, trace)

    def test_proven_delivery_must_be_unchecked(self):
        manifest, trace = fixture()
        trace["events"][7]["check"] = "site_result"
        with self.assertRaisesRegex(TraceError, "proven delivery must be unchecked"):
            validate(manifest, trace)

    def test_proven_site_cannot_boundary_reject(self):
        manifest, trace = fixture()
        trace["events"][7]["kind"] = "boundary_reject"
        with self.assertRaisesRegex(TraceError, "proven site cannot boundary-reject"):
            validate(manifest, trace)

    def test_checked_site_delivers_value_inside_site(self):
        manifest, trace = single_checked_call("ExprId", "deliver")
        self.assertEqual(
            validate(manifest, trace),
            ("outer:checked:plain:delivered:proceed=0",),
        )

    def test_checked_site_rejection_is_inside_exposed_arm(self):
        manifest, trace = single_checked_call("Result", "boundary_reject")
        self.assertEqual(
            validate(manifest, trace),
            ("outer:checked:plain:rejected:proceed=0",),
        )

    def test_checked_delivery_outside_site_is_rejected(self):
        manifest, trace = single_checked_call("Result", "deliver")
        with self.assertRaisesRegex(TraceError, "checked delivery of value outside Site"):
            validate(manifest, trace)

    def test_checked_site_must_run_boundary_check(self):
        manifest, trace = single_checked_call("ExprId", "deliver")
        trace["events"][2]["check"] = "none"
        with self.assertRaisesRegex(TraceError, "must run the boundary check"):
            validate(manifest, trace)

    def test_boundary_rejection_of_value_inside_site_is_rejected(self):
        manifest, trace = single_checked_call("ExprId", "boundary_reject")
        with self.assertRaisesRegex(TraceError, "rejected a value inside Site"):
            validate(manifest, trace)

    def test_concrete_caller_result_must_cover_semantic_bounds(self):
        manifest, trace = fixture()
        manifest["type_universe"].append("WrappedOther")
        manifest["calls"]["outer"]["caller_result_bounds"] = [
            "WrappedExprId",
            "WrappedOther",
        ]
        with self.assertRaisesRegex(TraceError, "does not cover semantic bounds"):
            validate(manifest, trace)

    def test_safe_broad_caller_result_may_be_imprecise(self):
        manifest, trace = fixture()
        manifest["calls"]["outer"]["caller_result_bounds"] = ["WrappedExprId"]
        self.assertEqual(len(validate(manifest, trace)), 2)

    def test_exact_caller_result_claim_rejects_spurious_known_type(self):
        manifest, trace = fixture()
        manifest["type_universe"].append("WrappedOther")
        manifest["subtype_pairs"].append(["WrappedOther", "WrappedResult"])
        call = manifest["calls"]["outer"]
        call["caller_result_bounds"] = ["WrappedExprId"]
        call["caller_representation_claim"] = "exact"
        with self.assertRaisesRegex(
            TraceError,
            "exact caller Result representation has mismatch",
        ):
            validate(manifest, trace)

    def test_exact_caller_result_claim_requires_declared_type_universe(self):
        manifest, trace = fixture()
        manifest["type_universe"] = []
        manifest["calls"]["inner"]["caller_representation_claim"] = "safe"
        manifest["calls"]["outer"]["caller_representation_claim"] = "exact"
        with self.assertRaisesRegex(TraceError, "needs nonempty type_universe"):
            validate(manifest, trace)

    def test_rekey_event_is_forbidden(self):
        manifest, trace = fixture()
        trace["events"].insert(
            1,
            {
                "seq": 2,
                "kind": "rekey",
                "invocation_id": "outer",
                "source_arm_id": "add-expr",
            },
        )
        renumber(trace)
        with self.assertRaisesRegex(TraceError, "forbidden typed-path event: rekey"):
            validate(manifest, trace)

    def test_untyped_dispatch_event_is_rejected(self):
        manifest, trace = fixture()
        trace["events"].insert(
            1,
            {
                "seq": 2,
                "kind": "untyped_message_dispatch",
                "invocation_id": "outer",
            },
        )
        renumber(trace)
        with self.assertRaisesRegex(TraceError, "forbidden typed-path event"):
            validate(manifest, trace)


class FinalRouteNegativeControlTests(unittest.TestCase):
    """Former bypass controls: a final target still produces handler entry."""

    def test_final_target_metadata_requires_ordinary_mediation(self):
        manifest, trace = fixture()
        plain = validate(manifest, trace)
        manifest["calls"]["outer"]["target_final"] = True
        manifest["calls"]["inner"]["target_final"] = True
        self.assertEqual(validate(manifest, trace), plain)

    def test_final_bypass_event_is_forbidden(self):
        manifest, trace = fixture()
        manifest["calls"]["outer"]["target_final"] = True
        trace["events"][0]["kind"] = "final_bypass"
        with self.assertRaisesRegex(
            TraceError,
            "forbidden typed-path event: final_bypass",
        ):
            validate(manifest, trace)

    def test_pre_ratification_bypass_trace_is_rejected(self):
        manifest, _ = fixture()
        call = manifest["calls"]["outer"]
        call["target_final"] = True
        call["expected_proceed_count"] = 0
        manifest["calls"] = {"outer": call}
        trace = {
            "schema_version": 3,
            "events": [
                {
                    "seq": 1,
                    "kind": "target_return",
                    "invocation_id": "outer",
                    "return_to": "caller",
                    "result_type": "ExprId",
                },
            ],
        }
        with self.assertRaisesRegex(TraceError, "must enter the handler"):
            validate(manifest, trace)

    def test_direct_target_return_to_caller_is_rejected(self):
        manifest, trace = fixture()
        trace["events"][5]["return_to"] = "caller"
        with self.assertRaisesRegex(TraceError, "not a ratified path"):
            validate(manifest, trace)


# ---------------------------------------------------------------------------
# Model-to-oracle differential controls
# ---------------------------------------------------------------------------

def _key(key):
    data = {
        "selector": key.selector,
        "generic": key.generic,
        "arguments": list(key.arguments),
        "result": key.result,
    }
    if hasattr(key, "arm_id"):
        data["arm_id"] = key.arm_id
    return data


def model_trace(spec, rules=RATIFIED_RULES):
    """Serialize one deterministic model run as a schema-3 manifest/trace."""

    built = build_event(spec, rules)
    assert built.ok and built.event is not None, built.reasons
    event = built.event
    graph = event.graph
    transform = None
    if spec.transform is not None:
        transform = {
            "argument_map": (
                None
                if spec.transform.argument_map is None
                else [list(row) for row in spec.transform.argument_map.rows]
            ),
            "result_map": [list(row) for row in spec.transform.result_map.rows],
        }

    events = []
    proceeds = 0
    current = None
    state = StubState(event, spec.program.instructions)
    while True:
        outcome = step(state, rules)
        if not outcome.advanced:
            break
        after = outcome.state
        record = {"invocation_id": "call"}
        if isinstance(state, StubState):
            record.update(
                kind="interception_enter",
                site=_key(event.site),
                exposed_arm=_key(event.exposed),
                source_arm=_key(event.source),
                exact_call={
                    "receiver": event.exact_call.receiver,
                    "selector": event.exact_call.selector,
                    "generic": event.exact_call.generic,
                    "arguments": list(event.exact_call.arguments),
                },
            )
        elif isinstance(after, TargetState):
            proceeds += 1
            current = f"p{proceeds}"
            record.update(
                kind="proceed_select",
                proceed_id=current,
                continuation_token=token(proceeds),
                arguments=list(after.target_call.arguments),
                target_arm=_key(after.target),
            )
        elif isinstance(state, TargetState):
            assert isinstance(after, HandlerState)
            record.update(
                kind="target_return",
                proceed_id=current,
                continuation_token=token(proceeds),
                result_type=after.last,
            )
        elif isinstance(after, ReturnedState):
            record.update(kind="handler_return", result_type=after.result)
        elif isinstance(after, DeliveredState):
            record.update(
                kind="deliver",
                check="site_result" if outcome.event == "deliver_checked" else "none",
                result_type=after.result,
            )
        elif isinstance(after, BoundaryRejectedState):
            record.update(
                kind="boundary_reject",
                check="site_result",
                result_type=after.result,
            )
        else:
            raise AssertionError(outcome)
        events.append(record)
        state = after
    renumber_events = {"schema_version": 3, "events": events}
    renumber(renumber_events)

    manifest = {
        "schema_version": 3,
        "template_only": False,
        "type_universe": list(graph.types),
        "subtype_pairs": [
            [child, parent]
            for child, parents in graph.parents
            for parent in parents
        ],
        "calls": {
            "call": {
                "site": _key(event.site),
                "site_mode": event.mode.value,
                "exposed_arm": _key(event.exposed),
                "source_arm": _key(event.source),
                "transform": transform,
                "exact_call": {
                    "receiver": event.exact_call.receiver,
                    "selector": event.exact_call.selector,
                    "generic": event.exact_call.generic,
                    "arguments": list(event.exact_call.arguments),
                },
                "parent_invocation_id": None,
                "parent_proceed_id": None,
                "target_final": bool(spec.finality.rows),
                "expected_proceed_count": proceeds,
            }
        },
    }
    return manifest, renumber_events


EXPR = DispatchKey("Builder", "add", ("Expr",))
STMT = DispatchKey("Builder", "add", ("Stmt",))


def canonical_spec(instructions, *, mapped=False, cert=None, mode=SiteMode.PROVEN, exact=EXPR, finality=FinalityIndex()):
    example = canonical_site_only_counterexample()
    return MachineSpec(
        source_world=example.world,
        target_world=example.world,
        site_cert=cert or (example.exposed_cert if mapped else example.cert),
        exact_call=exact,
        target_receiver="Builder",
        program=HandlerProgram(tuple(instructions)),
        site_mode=mode,
        transform=example.arm_transform if mapped else None,
        finality=finality,
    )


CLAIMED = CallCert("Builder", "add", ("Node",), "ExprId")


class ModelDifferentialTests(unittest.TestCase):
    def test_ratified_model_runs_validate(self):
        example = canonical_site_only_counterexample()
        cases = {
            "plain-identity": canonical_spec((Proceed(), ReturnLast())),
            "plain-stmt": canonical_spec((Proceed(), ReturnLast()), exact=STMT),
            "mapped": canonical_spec(
                (Proceed(), ReturnType("BoxExprId")), mapped=True
            ),
            "mapped-final-metadata": canonical_spec(
                (Proceed(), ReturnType("BoxExprId")),
                mapped=True,
                finality=FinalityIndex.all_arms_final(example.world),
            ),
            "checked-delivered": canonical_spec(
                (Proceed(), ReturnLast()), cert=CLAIMED, mode=SiteMode.CHECKED
            ),
            "checked-rejected": canonical_spec(
                (Proceed(), ReturnLast()),
                cert=CLAIMED,
                mode=SiteMode.CHECKED,
                exact=STMT,
            ),
            "mapped-checked-rejected": canonical_spec(
                (ReturnType("BoxExprId"),),
                mapped=True,
                cert=example.cert,
                mode=SiteMode.CHECKED,
            ),
        }
        expected = {
            "checked-rejected": "call:checked:plain:rejected:proceed=1",
            "mapped-checked-rejected": "call:checked:mapped:rejected:proceed=0",
        }
        for label, spec in cases.items():
            with self.subTest(label=label):
                observations = validate(*model_trace(spec))
                if label in expected:
                    self.assertEqual(observations, (expected[label],))

    def test_m1_mutant_trace_is_rejected(self):
        spec = canonical_spec(
            (Proceed(), ReturnLast()),
            cert=CLAIMED,
            mode=SiteMode.CHECKED,
            exact=STMT,
        )
        mutant = MachineRules(checked_delivery_tests_site=False)
        with self.assertRaisesRegex(TraceError, "must run the boundary check"):
            validate(*model_trace(spec, mutant))

    def test_m2_mutant_trace_is_rejected(self):
        spec = canonical_spec((ReturnType("BoxResult"),), mapped=True)
        mutant = MachineRules(handler_bound=HandlerBoundRule.SITE_ONLY)
        with self.assertRaisesRegex(TraceError, "exceeds selected exposed arm"):
            validate(*model_trace(spec, mutant))

    def test_m3_mutant_trace_is_rejected(self):
        spec = canonical_spec((Proceed(), ReturnLast()), mapped=True)
        mutant = MachineRules(continuation=ContinuationRule.EXPOSED_ARM)
        with self.assertRaisesRegex(TraceError, "exceeds selected exposed arm"):
            validate(*model_trace(spec, mutant))

    def test_bypass_mutant_trace_is_rejected(self):
        example = canonical_site_only_counterexample()
        spec = canonical_spec(
            (ReturnType("ExprId"),),
            finality=FinalityIndex.all_arms_final(example.world),
        )
        manifest, trace = model_trace(spec)
        trace["events"] = [
            dict(trace["events"][0], kind="final_bypass"),
            {
                "seq": 2,
                "kind": "target_return",
                "invocation_id": "call",
                "return_to": "caller",
                "result_type": "ExprId",
            },
        ]
        with self.assertRaisesRegex(TraceError, "final_bypass"):
            validate(manifest, trace)


if __name__ == "__main__":
    unittest.main()
