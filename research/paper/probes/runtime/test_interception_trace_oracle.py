"""Authored controls for interception_trace_oracle; intentionally not executed."""

import copy
import unittest

from .interception_trace_oracle import TraceError, validate


def fixture():
    manifest = {
        "schema_version": 1,
        "template_only": False,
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
                    "result": "Result",
                },
                "arm": {
                    "arm_id": "add-expr",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "ExprId",
                },
                "exact_call": {
                    "receiver": "Builder",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                },
                "parent_invocation_id": None,
                "target_final": False,
                "expected_proceed_count": 1,
                "handler_result_bound": "WrappedResult",
            },
            "inner": {
                "site": {
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "ExprId",
                },
                "arm": {
                    "arm_id": "add-expr-inner",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "ExprId",
                },
                "exact_call": {
                    "receiver": "Builder",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                },
                "parent_invocation_id": "outer",
                "target_final": False,
                "expected_proceed_count": 0,
                "handler_result_bound": "ExprId",
            },
        },
    }
    trace = {
        "events": [
            {
                "seq": 1,
                "kind": "interception_enter",
                "invocation_id": "outer",
                "site": manifest["calls"]["outer"]["site"],
                "arm": manifest["calls"]["outer"]["arm"],
                "exact_call": manifest["calls"]["outer"]["exact_call"],
            },
            {
                "seq": 2,
                "kind": "proceed_select",
                "invocation_id": "outer",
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
                "kind": "handler_return",
                "invocation_id": "outer",
                "result_type": "WrappedExprId",
            },
            {
                "seq": 4,
                "kind": "interception_enter",
                "invocation_id": "inner",
                "site": manifest["calls"]["inner"]["site"],
                "arm": manifest["calls"]["inner"]["arm"],
                "exact_call": manifest["calls"]["inner"]["exact_call"],
            },
            {
                "seq": 5,
                "kind": "handler_return",
                "invocation_id": "inner",
                "result_type": "ExprId",
            },
        ]
    }
    return manifest, trace


class InterceptionTraceOracleTests(unittest.TestCase):
    def test_valid_dual_index_trace(self):
        manifest, trace = fixture()
        observations = validate(manifest, trace)
        self.assertEqual(len(observations), 2)

    def test_reusing_outer_site_for_inner_stack_is_rejected(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["calls"]["inner"]["site"] = copy.deepcopy(
            manifest["calls"]["outer"]["site"]
        )
        with self.assertRaisesRegex(TraceError, "inner Site"):
            validate(manifest, trace)

    def test_proceed_result_widening_is_rejected(self):
        manifest, trace = fixture()
        trace = copy.deepcopy(trace)
        trace["events"][1]["target_arm"]["result"] = "Result"
        with self.assertRaisesRegex(TraceError, "widens retained Arm"):
            validate(manifest, trace)

    def test_site_arm_generic_mismatch_is_rejected(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["calls"]["outer"]["arm"]["generic"] = "G:Other"
        with self.assertRaisesRegex(TraceError, "generic descriptor mismatch"):
            validate(manifest, trace)

    def test_target_final_must_bypass_handler(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["calls"]["outer"]["target_final"] = True
        with self.assertRaisesRegex(TraceError, "final target must bypass"):
            validate(manifest, trace)

    def test_untyped_dispatch_event_is_rejected(self):
        manifest, trace = fixture()
        trace = copy.deepcopy(trace)
        trace["events"].insert(
            1,
            {
                "seq": 2,
                "kind": "untyped_message_dispatch",
                "invocation_id": "outer",
            },
        )
        for index, event in enumerate(trace["events"], start=1):
            event["seq"] = index
        with self.assertRaisesRegex(TraceError, "forbidden typed-path event"):
            validate(manifest, trace)


if __name__ == "__main__":
    unittest.main()
