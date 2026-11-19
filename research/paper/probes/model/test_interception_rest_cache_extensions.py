"""Focused rest/generic cache-identity controls for typed interception."""

import unittest

from .cache import CacheKey
from .core import Arm, DispatchKey, DispatchWorld, RouteEntry, RouteKey, TypeGraph
from .interception import (
    RestClauseStub,
    construct_rest_invocation,
    rest_invocation_uses_exact_selector,
)
from .semantic import ExactCall


class RestCacheExtensionTests(unittest.TestCase):
    def test_one_symbolic_stub_yields_distinct_exact_call_identities(self):
        stub = RestClauseStub(
            clause_id="rest-fetch",
            receiver_bound="Store",
            argument_bounds=("Key",),
            result_bound="Value",
            generic="G:value",
        )
        self.assertEqual(stub.generated_stub_count, 1)

        foo = stub.site_cert("fetchFoo")
        bar = stub.site_cert("fetchBar")
        self.assertNotEqual(foo.selector, bar.selector)
        self.assertNotEqual(foo.cert_id, bar.cert_id)
        self.assertEqual(foo.generic_descriptor, bar.generic_descriptor)

        foo_cache = CacheKey(
            "W",
            ExactCall("Store", "fetchFoo", ("Key",), "G:value"),
        )
        bar_cache = CacheKey(
            "W",
            ExactCall("Store", "fetchBar", ("Key",), "G:value"),
        )
        self.assertNotEqual(foo_cache, bar_cache)

    def test_generic_descriptor_is_part_of_rest_call_identity(self):
        plain = CacheKey(
            "W",
            ExactCall("Store", "fetchFoo", ("Key",), None),
        )
        generic = CacheKey(
            "W",
            ExactCall("Store", "fetchFoo", ("Key",), "G:value"),
        )
        self.assertNotEqual(plain, generic)

    def test_rest_invocation_records_exact_selector_and_fixed_generic(self):
        graph = TypeGraph(
            types=("Store", "Key", "Value"),
            parents=(),
            runtime_types=("Store", "Key", "Value"),
        )
        arms = (
            Arm(
                "fetch-key",
                ("Key",),
                "Value",
                "fetch-key-binding",
                "fetch-key-body",
            ),
        )
        world = DispatchWorld(
            graph=graph,
            entries=(
                RouteEntry(RouteKey("Store", "fetchFoo"), arms),
                RouteEntry(RouteKey("Store", "fetchBar"), arms),
            ),
            generic_descriptors=(None, "G:value"),
        )
        stub = RestClauseStub(
            clause_id="rest-fetch",
            receiver_bound="Store",
            argument_bounds=("Key",),
            result_bound="Value",
            generic="G:value",
        )

        evidences = []
        for selector in ("fetchFoo", "fetchBar"):
            exact = DispatchKey(
                "Store",
                selector,
                ("Key",),
                generic="G:value",
            )
            built = construct_rest_invocation(world, stub, exact)
            self.assertTrue(built.ok, built.reasons)
            assert built.evidence is not None
            self.assertTrue(
                rest_invocation_uses_exact_selector(
                    built.evidence,
                    selector,
                )
            )
            self.assertEqual(built.evidence.site.generic, "G:value")
            self.assertEqual(built.evidence.arm.generic, "G:value")
            evidences.append(built.evidence)

        self.assertNotEqual(
            evidences[0].site.selector,
            evidences[1].site.selector,
        )


if __name__ == "__main__":
    unittest.main()
