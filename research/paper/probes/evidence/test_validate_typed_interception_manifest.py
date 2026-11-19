import copy
import unittest

from research.paper.probes.evidence.validate_typed_interception_manifest import (
    validate_manifest,
)
from research.paper.probes.runtime.interception_trace_oracle import TraceError


def valid_manifest():
    return {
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
        "calls": {
            "call": {
                "site": {
                    "selector": "consume",
                    "generic": "G:Expr",
                    "arguments": ["LazyNode"],
                    "result": "WrappedResult",
                },
                "site_mode": "proven",
                "exposed_arm": {
                    "arm_id": "consume-expr@exposed",
                    "selector": "consume",
                    "generic": "G:Expr",
                    "arguments": ["LazyExpr"],
                    "result": "WrappedExprId",
                },
                "source_arm": {
                    "arm_id": "consume-expr",
                    "selector": "consume",
                    "generic": "G:Expr",
                    "arguments": ["Expr"],
                    "result": "ExprId",
                },
                "transform": {
                    "argument_map": [
                        ["Node", "LazyNode"],
                        ["Expr", "LazyExpr"],
                    ],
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
                "target_final": False,
                "expected_proceed_count": 0,
                "caller_result_bounds": ["WrappedResult"],
                "caller_representation_claim": "safe",
            }
        },
    }


class TypedInterceptionManifestValidatorTests(unittest.TestCase):
    def test_valid_schema3_manifest_passes_without_trace(self):
        self.assertEqual(
            validate_manifest(valid_manifest()),
            ("call:proven:mapped",),
        )

    def test_template_manifest_cannot_be_promoted(self):
        manifest = valid_manifest()
        manifest["template_only"] = True
        with self.assertRaisesRegex(TraceError, "template_only"):
            validate_manifest(manifest)

    def test_pre_ratification_field_is_rejected(self):
        manifest = valid_manifest()
        manifest["calls"]["call"]["rekey_arm"] = {}
        with self.assertRaisesRegex(TraceError, "pre-ratification field"):
            validate_manifest(manifest)

    def test_proven_exposed_result_must_refine_site_result(self):
        manifest = valid_manifest()
        manifest["calls"]["call"]["site"]["result"] = "ExprId"
        with self.assertRaisesRegex(TraceError, "lacks exposed result fact"):
            validate_manifest(manifest)

    def test_mapped_source_provenance_shape_must_match_transform(self):
        manifest = copy.deepcopy(valid_manifest())
        manifest["calls"]["call"]["source_arm"]["arguments"] = ["Node"]
        with self.assertRaisesRegex(TraceError, "MapPack"):
            validate_manifest(manifest)


if __name__ == "__main__":
    unittest.main()
