"""Focused controls for typed LowerArguments pack traversal."""

import unittest

from .interception_lower_arguments import (
    LoweringRecipe,
    MappedSlot,
    SlotKind,
    TypedValue,
    lower_pack,
    pack_topology,
    unsafe_lower_pack_erases_labels,
    unsafe_lower_pack_reorders_rest,
    well_typed_lowering,
)


class LowerArgumentsPackTests(unittest.TestCase):
    def setUp(self):
        self.recipe = LoweringRecipe(
            (
                ("A", "FA"),
                ("B", "FB"),
                ("C", "FC"),
                ("D", "FD"),
                ("E", "FE"),
                ("F", "FF"),
            )
        )
        self.pack = (
            MappedSlot(
                SlotKind.POSITIONAL,
                "A",
                "FA",
                TypedValue("FA", "a"),
            ),
            MappedSlot(
                SlotKind.LABELED,
                "B",
                "FB",
                TypedValue("FB", "b"),
                label="named",
            ),
            MappedSlot(
                SlotKind.POSITIONAL_REST,
                "C",
                "FC",
                TypedValue("FC", "c"),
            ),
            MappedSlot(
                SlotKind.LABELED_REST,
                "D",
                "FD",
                TypedValue("FD", "d"),
                label="options",
            ),
            MappedSlot(
                SlotKind.COMPLETE_REST,
                "E",
                "FE",
                TypedValue("FE", "e"),
            ),
            MappedSlot(
                SlotKind.ASSIGNED,
                "F",
                "FF",
                TypedValue("FF", "rhs"),
            ),
        )

    def test_lower_pack_preserves_order_labels_rest_and_assigned_lane(self):
        lowered = lower_pack(
            self.recipe,
            self.pack,
            well_typed_lowering,
        )

        self.assertEqual(pack_topology(lowered), pack_topology(self.pack))
        self.assertEqual(
            tuple(slot.type_id for slot in lowered),
            ("A", "B", "C", "D", "E", "F"),
        )
        self.assertEqual(lowered[1].label, "named")
        self.assertEqual(lowered[3].label, "options")
        self.assertIs(lowered[-1].kind, SlotKind.ASSIGNED)

    def test_lowering_is_pointwise_and_does_not_need_inverse_value_law(self):
        lowered = lower_pack(
            self.recipe,
            self.pack,
            well_typed_lowering,
        )
        self.assertEqual(
            lowered[0].value.payload,
            ("lowered", "a"),
        )
        self.assertNotEqual(
            lowered[0].value.payload,
            self.pack[0].value.payload,
        )

    def test_missing_fa_row_is_rejected(self):
        recipe = LoweringRecipe((("A", "FA"),))
        with self.assertRaises(KeyError):
            lower_pack(recipe, self.pack, well_typed_lowering)

    def test_slot_exposed_type_must_equal_fa_of_source(self):
        broken = (
            MappedSlot(
                SlotKind.POSITIONAL,
                "A",
                "WRONG",
                TypedValue("WRONG", "a"),
            ),
        )
        with self.assertRaisesRegex(
            ValueError,
            "does not match FA",
        ):
            lower_pack(self.recipe, broken, well_typed_lowering)

    def test_mapped_value_must_inhabit_exposed_slot_type(self):
        broken = (
            MappedSlot(
                SlotKind.POSITIONAL,
                "A",
                "FA",
                TypedValue("OTHER", "a"),
            ),
        )
        with self.assertRaisesRegex(
            ValueError,
            "does not inhabit exposed slot type",
        ):
            lower_pack(self.recipe, broken, well_typed_lowering)

    def test_user_lowering_must_return_source_type(self):
        def wrong_lower(source_type, value):
            return TypedValue("Not" + source_type, value.payload)

        with self.assertRaisesRegex(
            ValueError,
            "outside source type",
        ):
            lower_pack(self.recipe, self.pack, wrong_lower)

    def test_label_contract_is_checked(self):
        broken = (
            MappedSlot(
                SlotKind.LABELED,
                "B",
                "FB",
                TypedValue("FB", "b"),
                label=None,
            ),
        )
        with self.assertRaisesRegex(
            ValueError,
            "requires a nonempty label",
        ):
            lower_pack(self.recipe, broken, well_typed_lowering)

    def test_rest_reordering_mutant_changes_topology(self):
        mutant = unsafe_lower_pack_reorders_rest(
            self.recipe,
            self.pack,
            well_typed_lowering,
        )
        self.assertNotEqual(
            pack_topology(mutant),
            pack_topology(self.pack),
        )

    def test_label_erasure_mutant_changes_topology(self):
        mutant = unsafe_lower_pack_erases_labels(
            self.recipe,
            self.pack,
            well_typed_lowering,
        )
        self.assertNotEqual(
            pack_topology(mutant),
            pack_topology(self.pack),
        )


if __name__ == "__main__":
    unittest.main()
