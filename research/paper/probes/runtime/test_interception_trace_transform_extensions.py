"""Schema-3 oracle controls for nonidentity argument maps and provenance."""

import copy
import unittest

from .interception_trace_oracle import TraceError, validate


def mapped_call(*, invocation_id="call", source_arm_id="consume-expr"):
    call = {
        "site": {
            "selector": "consume",
            "generic": "G:Expr",
            "arguments": ["LazyNode"],
            "result": "WrappedResult",
        },
        "site_mode": "proven",
        "exposed_arm": {
            "arm_id": f"{source_arm_id}@exposed",
            "selector": "consume",
            "generic": "G:Expr",
            "arguments": ["LazyExpr"],
            "result": "WrappedExprId",
        },
        "source_arm": {
            "arm_id": source_arm_id,
            "selector": "consume",
            "generic": "G:Expr",
            "arguments": ["Expr"],
            "result": "ExprId",
        },
        "transform": {
            "argument_map": [["Node", "LazyNode"], ["Expr", "LazyExpr"]],
            "result_map": [
                ["Result", "WrappedResult"],
                ["ExprId", "WrappedExprId"],
            ],
        },
        "exact_call": {
            "receiver": "Builder",
            "selector": "consume",
            "generic": "G:Expr",
            "arguments": ["LazyExpr"],
        },
        "parent_invocation_id": None,
        "parent_proceed_id": None,
        "expected_proceed_count": 0,
        "caller_result_bounds": ["WrappedResult"],
        "caller_representation_claim": "safe",
    }
    trace = [
        {
            "kind": "interception_enter",
            "invocation_id": invocation_id,
            "site": copy.deepcopy(call["site"]),
            "exposed_arm": copy.deepcopy(call["exposed_arm"]),
            "source_arm": copy.deepcopy(call["source_arm"]),
            "exact_call": copy.deepcopy(call["exact_call"]),
        },
        {
            "kind": "handler_return",
            "invocation_id": invocation_id,
            "result_type": "WrappedExprId",
        },
        {
            "kind": "deliver",
            "invocation_id": invocation_id,
            "check": "none",
            "result_type": "WrappedExprId",
        },
    ]
    return call, trace


def manifest_and_trace(calls):
    manifest = {
        "schema_version": 3,
        "template_only": False,
        "type_universe": [
            "Builder",
            "Node",
            "Expr",
            "Result",
            "ExprId",
            "LazyNode",
            "LazyExpr",
            "WrappedResult",
            "WrappedExprId",
        ],
        "subtype_pairs": [
            ["Expr", "Node"],
            ["ExprId", "Result"],
            ["LazyExpr", "LazyNode"],
            ["WrappedExprId", "WrappedResult"],
        ],
        "calls": {},
    }
    events = []
    seq = 1
    for invocation_id, source_arm_id in calls:
        call, call_events = mapped_call(
            invocation_id=invocation_id,
            source_arm_id=source_arm_id,
        )
        manifest["calls"][invocation_id] = call
        for event in call_events:
            event["seq"] = seq
            seq += 1
            events.append(event)
    return manifest, {"schema_version": 3, "events": events}


class TransformTraceExtensionTests(unittest.TestCase):
    def test_nonidentity_fa_trace_is_accepted_without_source_preselection(self):
        manifest, trace = manifest_and_trace((("call", "consume-expr"),))
        self.assertEqual(
            validate(manifest, trace),
            ("call:proven:mapped:delivered:proceed=0",),
        )

    def test_provenance_collision_keeps_each_source_identity(self):
        manifest, trace = manifest_and_trace(
            (("left", "left-source"), ("right", "right-source"))
        )
        observations = validate(manifest, trace)
        self.assertEqual(len(observations), 2)

        # Equal exposed shapes are not enough to recover provenance.
        trace["events"][3]["source_arm"] = copy.deepcopy(
            manifest["calls"]["left"]["source_arm"]
        )
        with self.assertRaisesRegex(TraceError, "differs from manifest provenance"):
            validate(manifest, trace)

    def test_argument_map_is_checked_slotwise(self):
        manifest, trace = manifest_and_trace((("call", "consume-expr"),))
        manifest["calls"]["call"]["exposed_arm"]["arguments"] = ["LazyNode"]
        with self.assertRaisesRegex(TraceError, "MapPack\\(source, FA\\)"):
            validate(manifest, trace)

    def test_fixed_generic_mismatch_is_rejected(self):
        manifest, trace = manifest_and_trace((("call", "consume-expr"),))
        manifest["calls"]["call"]["source_arm"]["generic"] = "G:Other"
        with self.assertRaisesRegex(TraceError, "generic descriptor mismatch"):
            validate(manifest, trace)


if __name__ == "__main__":
    unittest.main()
