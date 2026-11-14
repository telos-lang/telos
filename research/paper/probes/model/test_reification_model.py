"""Authored exact-reification controls for P13. Intentionally not executed here."""

import unittest

from .checker import check_semantic_call
from .core import Arm, DispatchWorld, RouteEntry, RouteKey, TypeGraph
from .decisions import DecisionKind, ReasonCode
from .reification import (
    EvidenceDescriptor,
    GenericBinding,
    GenericEnvironment,
    ReifiedCall,
    UnsupportedBoundedProjection,
    descriptor,
    to_bounded_exact_call,
)
from .semantic import StructuralCallCert


class ReificationModelTests(unittest.TestCase):
    def test_generic_instantiations_share_nominal_but_not_exact_identity(self):
        integer = descriptor("universe", "Int")
        text = descriptor("universe", "Text")
        box_int = descriptor("example", "Box", integer)
        box_text = descriptor("example", "Box", text)

        self.assertEqual(box_int.nominal_only_key(), "Box")
        self.assertEqual(box_text.nominal_only_key(), "Box")
        self.assertNotEqual(
            box_int.canonical_type_id(),
            box_text.canonical_type_id(),
        )

    def test_same_spelling_in_distinct_modules_is_not_equal(self):
        left = descriptor("module.left", "Thing")
        right = descriptor("module.right", "Thing")
        self.assertEqual(left.nominal_only_key(), right.nominal_only_key())
        self.assertNotEqual(
            left.canonical_type_id(),
            right.canonical_type_id(),
        )

    def test_variant_and_proxy_generated_identity_are_exact_discriminators(self):
        never = descriptor("universe", "Never")
        none = descriptor(
            "universe",
            "Option",
            never,
            variant="None",
        )
        target = descriptor("example", "Target")
        proxy_a = descriptor(
            "proxy.runtime",
            "GeneratedProxy",
            target,
            generated_identity="proxy-shape-a",
        )
        proxy_b = descriptor(
            "proxy.runtime",
            "GeneratedProxy",
            target,
            generated_identity="proxy-shape-b",
        )

        self.assertNotEqual(none.canonical_type_id(), never.canonical_type_id())
        self.assertNotEqual(
            proxy_a.canonical_type_id(),
            proxy_b.canonical_type_id(),
        )

    def test_generic_environment_is_owner_qualified_and_value_sensitive(self):
        integer = descriptor("universe", "Int")
        text = descriptor("universe", "Text")

        int_env = GenericEnvironment(
            (GenericBinding("example.f", "G", integer),)
        )
        text_env = GenericEnvironment(
            (GenericBinding("example.f", "G", text),)
        )
        other_owner = GenericEnvironment(
            (GenericBinding("example.g", "G", integer),)
        )

        self.assertNotEqual(
            int_env.canonical_generic_id(),
            text_env.canonical_generic_id(),
        )
        self.assertNotEqual(
            int_env.canonical_generic_id(),
            other_owner.canonical_generic_id(),
        )

    def test_witness_evidence_changes_rich_query_but_cannot_be_dropped(self):
        animal = descriptor("example", "Animal")
        dog = descriptor("example", "Dog")
        witness_a = EvidenceDescriptor(
            "example.protocols",
            "Renderable",
            dog,
            "renderable-dog-v1",
        )
        witness_b = EvidenceDescriptor(
            "example.protocols",
            "Renderable",
            dog,
            "renderable-dog-v2",
        )

        first = ReifiedCall(
            receiver=animal,
            selector="render",
            arguments=(),
            evidence=(witness_a,),
        )
        second = ReifiedCall(
            receiver=animal,
            selector="render",
            arguments=(),
            evidence=(witness_b,),
        )
        self.assertEqual(first.nominal_only_key(), second.nominal_only_key())
        self.assertNotEqual(
            first.canonical_query_id(),
            second.canonical_query_id(),
        )
        with self.assertRaises(UnsupportedBoundedProjection):
            to_bounded_exact_call(first)

    def test_nondefault_lookup_context_cannot_be_silently_projected(self):
        call = ReifiedCall(
            receiver=descriptor("example", "Dog"),
            selector="speak",
            arguments=(),
            lookup_context="super:example.Animal",
        )
        with self.assertRaises(UnsupportedBoundedProjection):
            to_bounded_exact_call(call)

    def test_supported_subset_projects_module_generic_exactness(self):
        integer = descriptor("universe", "Int")
        box_int = descriptor("example", "Box", integer)
        env = GenericEnvironment(
            (GenericBinding("example.call", "G", integer),)
        )
        call = ReifiedCall(
            receiver=box_int,
            selector="get",
            arguments=(integer,),
            generic_environment=env,
        )
        exact = to_bounded_exact_call(call)
        self.assertEqual(exact.receiver, box_int.canonical_type_id())
        self.assertEqual(
            exact.arguments,
            (integer.canonical_type_id(),),
        )
        self.assertEqual(
            exact.generic,
            env.canonical_generic_id(),
        )

    def test_static_receiver_domain_covers_both_exact_generic_instances(self):
        integer = descriptor("universe", "Int")
        text = descriptor("universe", "Text")
        box_int = descriptor("example", "Box", integer)
        box_text = descriptor("example", "Box", text)
        box_int_id = box_int.canonical_type_id()
        box_text_id = box_text.canonical_type_id()

        graph = TypeGraph(
            types=(
                "Object",
                "Box",
                "TextResult",
                box_int_id,
                box_text_id,
            ),
            parents=(
                ("Box", ("Object",)),
                (box_int_id, ("Box",)),
                (box_text_id, ("Box",)),
                ("TextResult", ("Object",)),
            ),
            runtime_types=(
                box_int_id,
                box_text_id,
                "TextResult",
            ),
        )
        arm_int = Arm(
            "box-int-arm",
            (),
            "TextResult",
            "box-int-binding",
            "box-int-body",
        )
        arm_text = Arm(
            "box-text-arm",
            (),
            "TextResult",
            "box-text-binding",
            "box-text-body",
        )
        world = DispatchWorld(
            graph=graph,
            entries=(
                RouteEntry(
                    RouteKey(box_int_id, "describe"),
                    (arm_int,),
                ),
                RouteEntry(
                    RouteKey(box_text_id, "describe"),
                    (arm_text,),
                ),
            ),
            generic_descriptors=(None,),
            world_id="generic-box-world",
        )
        cert = StructuralCallCert.emit(
            graph,
            cert_id="box-describe",
            receiver_bound="Box",
            selector="describe",
            argument_bounds=(),
            generic=None,
            result_bound="TextResult",
        )
        self.assertEqual(
            {call.receiver for call in cert.exact_domain},
            {box_int_id, box_text_id},
        )
        self.assertTrue(check_semantic_call(world, cert).accepted)

        missing_text = DispatchWorld(
            graph=graph,
            entries=(
                RouteEntry(
                    RouteKey(box_int_id, "describe"),
                    (arm_int,),
                ),
            ),
            generic_descriptors=(None,),
            world_id="missing-box-text",
        )
        rejected = check_semantic_call(missing_text, cert)
        self.assertEqual(rejected.kind, DecisionKind.REJECT)
        self.assertIn(
            ReasonCode.UNCOVERED_TUPLE.value,
            rejected.reasons,
        )


if __name__ == "__main__":
    unittest.main()
