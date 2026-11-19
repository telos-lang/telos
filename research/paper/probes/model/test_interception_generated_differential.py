"""Small deterministic differential controls for transformed interception."""

import unittest

from .core import SelectionKind, RouteKey, select_minima
from .interception import (
    construct_transformation,
    derive_transformed_surface,
    mapped_arm_shape_holds,
    proceed_select,
)
from .interception_generators import generate_transform_chain_case


class GeneratedTransformDifferentialTests(unittest.TestCase):
    def test_generated_nonidentity_maps_select_exposed_first(self):
        for seed in range(8):
            with self.subTest(seed=seed):
                case = generate_transform_chain_case(seed)
                self.assertTrue(case.source_world.well_formed())

                derived = derive_transformed_surface(
                    case.source_world,
                    case.transform,
                )
                self.assertTrue(derived.ok, derived.reasons)
                assert derived.surface is not None

                wrong_preselection = select_minima(
                    case.source_world,
                    case.mapped_exact_call,
                )
                self.assertIs(wrong_preselection.kind, SelectionKind.MISS)

                exposed_selection = select_minima(
                    derived.surface.exposed_world,
                    case.mapped_exact_call,
                )
                self.assertIs(
                    exposed_selection.kind,
                    SelectionKind.SELECTED,
                )
                assert exposed_selection.arm is not None

                built = construct_transformation(
                    derived.surface,
                    case.exposed_cert,
                    case.mapped_exact_call,
                )
                self.assertTrue(built.ok, built.reasons)
                assert built.evidence is not None

                self.assertEqual(
                    built.evidence.source.arm_id,
                    case.expected_source_arm_id,
                )
                self.assertEqual(
                    built.evidence.exposed.arm_id,
                    exposed_selection.arm.arm_id,
                )
                self.assertTrue(
                    mapped_arm_shape_holds(
                        case.transform,
                        built.evidence.source,
                        built.evidence.exposed,
                    )
                )
                self.assertEqual(
                    built.evidence.site.generic,
                    case.exposed_cert.generic_descriptor,
                )
                self.assertEqual(
                    built.evidence.exposed.generic,
                    case.exposed_cert.generic_descriptor,
                )
                self.assertEqual(
                    built.evidence.source.generic,
                    case.exposed_cert.generic_descriptor,
                )

    def test_generated_provenance_agrees_with_independent_source_selection(self):
        for seed in range(8):
            with self.subTest(seed=seed):
                case = generate_transform_chain_case(seed)
                source = select_minima(
                    case.source_world,
                    case.source_exact_call,
                )
                self.assertIs(source.kind, SelectionKind.SELECTED)
                assert source.arm is not None

                derived = derive_transformed_surface(
                    case.source_world,
                    case.transform,
                )
                assert derived.surface is not None
                built = construct_transformation(
                    derived.surface,
                    case.exposed_cert,
                    case.mapped_exact_call,
                )
                assert built.evidence is not None

                self.assertEqual(
                    source.arm.arm_id,
                    case.expected_source_arm_id,
                )
                self.assertEqual(
                    built.evidence.source.arm_id,
                    source.arm.arm_id,
                )

                route = RouteKey(
                    case.mapped_exact_call.receiver,
                    case.mapped_exact_call.selector,
                )
                retained = derived.surface.source_of(
                    route,
                    built.evidence.exposed.arm_id,
                )
                self.assertIsNotNone(retained)
                assert retained is not None
                self.assertEqual(retained.arm_id, source.arm.arm_id)

    def test_declaration_order_does_not_change_selected_source_identity(self):
        selected = []
        for seed in range(8):
            case = generate_transform_chain_case(seed)
            derived = derive_transformed_surface(
                case.source_world,
                case.transform,
            )
            assert derived.surface is not None
            built = construct_transformation(
                derived.surface,
                case.exposed_cert,
                case.mapped_exact_call,
            )
            assert built.evidence is not None
            selected.append(
                (
                    built.evidence.source.arm_id,
                    built.evidence.exposed.result,
                )
            )
        self.assertEqual(len(set(selected)), 1)

    def test_generated_proceed_reselects_under_retained_source_contract(self):
        for seed in range(4):
            with self.subTest(seed=seed):
                case = generate_transform_chain_case(seed)
                derived = derive_transformed_surface(
                    case.source_world,
                    case.transform,
                )
                assert derived.surface is not None
                built = construct_transformation(
                    derived.surface,
                    case.exposed_cert,
                    case.mapped_exact_call,
                )
                assert built.evidence is not None

                proceeded = proceed_select(
                    case.source_world,
                    built.evidence.source,
                    target_receiver="Builder",
                    arguments=case.source_exact_call.arguments,
                )
                self.assertTrue(proceeded.ok, proceeded.reasons)
                assert proceeded.target_arm is not None
                self.assertEqual(
                    proceeded.target_arm.arm_id,
                    case.expected_source_arm_id,
                )


if __name__ == "__main__":
    unittest.main()
