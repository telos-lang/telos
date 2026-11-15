"""Authored controls for interception_trace_oracle; intentionally not executed."""

import copy
import unittest

from .interception_trace_oracle import TraceError, validate


def fixture():
    manifest = {
        "schema_version": 2,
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
                    "result": "Result",
                },
                "arm": {
                    "arm_id": "add-expr",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "ExprId",
                },
                "entry_target_arm": {
                    "arm_id": "target-expr",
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
                "parent_proceed_id": None,
                "target_final": False,
                "expected_proceed_count": 1,
                "handler_mode": "mapped",
                "handler_result_bound": "WrappedExprId",
                "caller_result_bounds": ["WrappedResult"],
                "caller_result_type": "WrappedResult",
                "caller_representation_claim": "safe",
                "rekey_arm": {
                    "arm_id": "mapped-add-expr",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "WrappedExprId",
                },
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
                "entry_target_arm": {
                    "arm_id": "target-expr-inner",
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
                "parent_proceed_id": "outer-p1",
                "target_final": False,
                "expected_proceed_count": 0,
                "handler_mode": "ordinary",
                "handler_result_bound": "ExprId",
                "caller_result_bounds": ["ExprId"],
                "caller_result_type": "ExprId",
                "caller_representation_claim": "exact",
                "rekey_arm": None,
            },
        },
    }
    trace = {
        "schema_version": 2,
        "events": [
            {
                "seq": 1,
                "kind": "interception_enter",
                "invocation_id": "outer",
                "site": manifest["calls"]["outer"]["site"],
                "arm": manifest["calls"]["outer"]["arm"],
                "entry_target_arm": manifest["calls"]["outer"]["entry_target_arm"],
                "exact_call": manifest["calls"]["outer"]["exact_call"],
            },
            {
                "seq": 2,
                "kind": "rekey",
                "invocation_id": "outer",
                "source_arm_id": "add-expr",
                "target_arm": manifest["calls"]["outer"]["rekey_arm"],
            },
            {
                "seq": 3,
                "kind": "proceed_select",
                "invocation_id": "outer",
                "proceed_id": "outer-p1",
                "continuation_token": {
                    "fiber_seq": 1,
                    "frame_index": 7,
                    "generation": 42,
                    "ordinal": 1,
                },
                "target_arm": {
                    "arm_id": "target-expr",
                    "selector": "add",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "ExprId",
                },
            },
            {
                "seq": 4,
                "kind": "interception_enter",
                "invocation_id": "inner",
                "parent_continuation_token": {
                    "fiber_seq": 1,
                    "frame_index": 7,
                    "generation": 42,
                    "ordinal": 1,
                },
                "site": manifest["calls"]["inner"]["site"],
                "arm": manifest["calls"]["inner"]["arm"],
                "entry_target_arm": manifest["calls"]["inner"]["entry_target_arm"],
                "exact_call": manifest["calls"]["inner"]["exact_call"],
            },
            {
                "seq": 5,
                "kind": "handler_return",
                "invocation_id": "inner",
                "result_type": "ExprId",
            },
            {
                "seq": 6,
                "kind": "target_return",
                "invocation_id": "outer",
                "proceed_id": "outer-p1",
                "continuation_token": {
                    "fiber_seq": 1,
                    "frame_index": 7,
                    "generation": 42,
                    "ordinal": 1,
                },
                "return_to": "handler",
                "result_type": "ExprId",
            },
            {
                "seq": 7,
                "kind": "handler_return",
                "invocation_id": "outer",
                "result_type": "WrappedExprId",
            },
        ]
    }
    return manifest, trace


class InterceptionTraceOracleTests(unittest.TestCase):
    def test_valid_dual_index_trace(self):
        manifest, trace = fixture()
        observations = validate(manifest, trace)
        self.assertEqual(len(observations), 2)


    def test_nested_invocation_requires_parent_proceed_id(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["calls"]["inner"]["parent_proceed_id"] = None
        with self.assertRaisesRegex(
            TraceError,
            "needs nonempty parent_proceed_id",
        ):
            validate(manifest, trace)

    def test_child_caller_contract_must_fit_parent_source_arm(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        child = manifest["calls"]["inner"]
        child["handler_mode"] = "mapped"
        child["handler_result_bound"] = "WrappedExprId"
        child["caller_result_bounds"] = ["WrappedExprId"]
        child["caller_result_type"] = "WrappedExprId"
        child["caller_representation_claim"] = "exact"
        child["rekey_arm"] = {
            "arm_id": "mapped-add-expr-inner",
            "selector": "add",
            "generic": "G:Expr",
            "arguments": ["Expr"],
            "result": "WrappedExprId",
        }
        with self.assertRaisesRegex(
            TraceError,
            "child caller result exceeds parent source Arm",
        ):
            validate(manifest, trace)

    def test_child_parent_continuation_token_must_match_parent_proceed(self):
        manifest, trace = fixture()
        trace = copy.deepcopy(trace)
        trace["events"][3]["parent_continuation_token"]["ordinal"] = 2
        with self.assertRaisesRegex(
            TraceError,
            "child parent continuation token does not match parent Proceed",
        ):
            validate(manifest, trace)

    def test_parent_resume_continuation_token_must_match_proceed(self):
        manifest, trace = fixture()
        trace = copy.deepcopy(trace)
        trace["events"][5]["continuation_token"]["generation"] = 99
        with self.assertRaisesRegex(
            TraceError,
            "target return continuation token differs from Proceed",
        ):
            validate(manifest, trace)

    def test_proceed_requires_runtime_continuation_token(self):
        manifest, trace = fixture()
        trace = copy.deepcopy(trace)
        del trace["events"][2]["continuation_token"]
        with self.assertRaisesRegex(
            TraceError,
            "expected object",
        ):
            validate(manifest, trace)

    def test_child_completion_must_equal_parent_resume_result_type(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        trace = copy.deepcopy(trace)
        manifest["type_universe"].append("NarrowExprId")
        manifest["subtype_pairs"].append(
            ["NarrowExprId", "ExprId"]
        )
        trace["events"][4]["result_type"] = "NarrowExprId"
        with self.assertRaisesRegex(
            TraceError,
            "child completion does not match parent resume result",
        ):
            validate(manifest, trace)

    def test_child_lifecycle_must_be_nested_inside_parent_proceed(self):
        manifest, trace = fixture()
        trace = copy.deepcopy(trace)
        events = trace["events"]
        trace["events"] = [
            events[0],
            events[1],
            events[2],
            events[5],
            events[3],
            events[4],
            events[6],
        ]
        for index, event in enumerate(trace["events"], start=1):
            event["seq"] = index
        with self.assertRaisesRegex(
            TraceError,
            "not nested inside parent Proceed",
        ):
            validate(manifest, trace)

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
        trace["events"][2]["target_arm"]["result"] = "Result"
        with self.assertRaisesRegex(TraceError, "widens retained Arm"):
            validate(manifest, trace)

    def test_target_return_must_fit_selected_proceed_arm(self):
        manifest, trace = fixture()
        trace = copy.deepcopy(trace)
        trace["events"][5]["result_type"] = "Result"
        with self.assertRaisesRegex(TraceError, "target return exceeds"):
            validate(manifest, trace)

    def test_proceed_requires_matching_target_return(self):
        manifest, trace = fixture()
        trace = copy.deepcopy(trace)
        trace["events"] = [
            event
            for event in trace["events"]
            if event["kind"] != "target_return"
        ]
        for index, event in enumerate(trace["events"], start=1):
            event["seq"] = index
        with self.assertRaisesRegex(TraceError, "lifecycle mismatch"):
            validate(manifest, trace)

    def test_entry_target_must_admit_exact_runtime_arguments(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["subtype_pairs"].append(["NarrowExpr", "Expr"])
        manifest["calls"]["outer"]["entry_target_arm"]["arguments"] = ["NarrowExpr"]
        with self.assertRaisesRegex(
            TraceError,
            "exact arguments are outside entry target Arm",
        ):
            validate(manifest, trace)

    def test_site_arm_generic_mismatch_is_rejected(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["calls"]["outer"]["arm"]["generic"] = "G:Other"
        with self.assertRaisesRegex(TraceError, "generic descriptor mismatch"):
            validate(manifest, trace)

    def test_rekey_must_preserve_arm_arguments(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["calls"]["outer"]["rekey_arm"]["arguments"] = ["Node"]
        with self.assertRaisesRegex(TraceError, "Rekey arguments"):
            validate(manifest, trace)

    def test_traced_rekey_must_match_independent_manifest(self):
        manifest, trace = fixture()
        trace = copy.deepcopy(trace)
        trace["events"][1]["target_arm"]["result"] = "WrappedResult"
        with self.assertRaisesRegex(TraceError, "traced Rekey differs"):
            validate(manifest, trace)

    def test_mapped_handler_bound_must_be_rekeyed_arm_result(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["calls"]["outer"]["handler_result_bound"] = "WrappedResult"
        with self.assertRaisesRegex(TraceError, "rekeyed Arm result"):
            validate(manifest, trace)

    def test_final_target_must_bypass_handler(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        call = manifest["calls"]["outer"]
        call["target_final"] = True
        call["expected_proceed_count"] = 0
        call["handler_mode"] = "ordinary"
        call["handler_result_bound"] = "ExprId"
        call["caller_result_bounds"] = ["Result"]
        call["caller_result_type"] = "Result"
        call["caller_representation_claim"] = "safe"
        call["rekey_arm"] = None
        with self.assertRaisesRegex(
            TraceError,
            "final target must bypass",
        ):
            validate(manifest, trace)

    def test_final_mapped_arm_cannot_change_result_identity(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["calls"]["outer"]["target_final"] = True
        with self.assertRaisesRegex(
            TraceError,
            "final mapped Arm must preserve result identity",
        ):
            validate(manifest, trace)

    def test_handler_return_must_be_last_lifecycle_event(self):
        manifest, trace = fixture()
        trace = copy.deepcopy(trace)
        trace["events"].append(
            {
                "seq": 8,
                "kind": "post_handler_marker",
                "invocation_id": "outer",
            }
        )
        with self.assertRaisesRegex(
            TraceError,
            "handler_return must be final",
        ):
            validate(manifest, trace)


    def test_concrete_caller_result_must_cover_semantic_bounds(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        call = manifest["calls"]["outer"]
        call["caller_result_bounds"] = ["WrappedExprId"]
        call["caller_result_type"] = "Result"
        with self.assertRaisesRegex(
            TraceError,
            "does not cover semantic bounds",
        ):
            validate(manifest, trace)

    def test_safe_broad_caller_result_may_be_imprecise(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        call = manifest["calls"]["outer"]
        call["caller_result_bounds"] = ["WrappedExprId"]
        call["caller_result_type"] = "WrappedResult"
        call["caller_representation_claim"] = "safe"

        observations = validate(manifest, trace)
        self.assertEqual(len(observations), 2)

    def test_exact_caller_result_claim_rejects_spurious_known_type(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["type_universe"].append("WrappedOther")
        manifest["subtype_pairs"].append(
            ["WrappedOther", "WrappedResult"]
        )
        call = manifest["calls"]["outer"]
        call["caller_result_bounds"] = ["WrappedExprId"]
        call["caller_result_type"] = "WrappedResult"
        call["caller_representation_claim"] = "exact"

        with self.assertRaisesRegex(
            TraceError,
            "exact caller Result representation has mismatch",
        ):
            validate(manifest, trace)

    def test_exact_caller_result_claim_requires_declared_type_universe(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        manifest["type_universe"] = []
        call = manifest["calls"]["outer"]
        call["caller_result_bounds"] = ["WrappedExprId"]
        call["caller_result_type"] = "WrappedExprId"
        call["caller_representation_claim"] = "exact"

        with self.assertRaisesRegex(
            TraceError,
            "needs nonempty type_universe",
        ):
            validate(manifest, trace)

    def test_valid_final_bypass_returns_direct_target_to_caller(self):
        manifest, trace = fixture()
        manifest = copy.deepcopy(manifest)
        call = manifest["calls"]["outer"]
        call["target_final"] = True
        call["expected_proceed_count"] = 0
        call["handler_mode"] = "ordinary"
        call["handler_result_bound"] = "ExprId"
        call["caller_result_bounds"] = ["Result"]
        call["caller_result_type"] = "Result"
        call["caller_representation_claim"] = "safe"
        call["rekey_arm"] = None
        manifest["calls"] = {"outer": call}

        trace = {
            "schema_version": 2,
            "events": [
                {
                    "seq": 1,
                    "kind": "final_bypass",
                    "invocation_id": "outer",
                    "site": call["site"],
                    "arm": call["arm"],
                    "entry_target_arm": call["entry_target_arm"],
                    "exact_call": call["exact_call"],
                },
                {
                    "seq": 2,
                    "kind": "target_return",
                    "invocation_id": "outer",
                    "return_to": "caller",
                    "result_type": "ExprId",
                },
            ],
        }

        observations = validate(manifest, trace)
        self.assertEqual(
            observations,
            ("outer:final-bypass:proceed=0",),
        )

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
