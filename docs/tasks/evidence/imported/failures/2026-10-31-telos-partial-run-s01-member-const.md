# Partial test run: S01 member `const` change, 2026-10-31

Ledger entry for the verification runs of the C00 Wave 1 and S01 change. Index and conventions: [README](README.md).

## Summary

| Field | Value |
|---|---|
| Commit under test | `d70b637c8` (`main`) plus uncommitted working-tree changes: C00 spec amendments, S01 member `const` contract, parser placement rules, and tests. The same content is now committed as `bd46a3bf4` (specs) and `352e7e8dd` (S01 change and regenerated artifact) |
| Environment | macOS arm64, `nightly-2026-07-10`, debug profile. `RUST_TEST_THREADS=2`, `-j 2`. `CARGO_INCREMENTAL=0` for the runs after `cargo clean` |
| Status | Partial. Stopped at the user's request while the `telos-core` `core` integration binary was running. No baseline run at `d70b637c8` in this session, so no failure is marked pre-existing by a run |

## Results by command

| Command | Result | Note |
|---|---|---|
| `cargo check --workspace --all-targets` | exit 0 | Two unused-import warnings in `telos-semantic` (`checker/annotation_elaboration.rs:11`, `core_surface/conformance.rs:3`). Not from this change |
| `cargo clippy -p telos-ast --all-targets` | exit 0 | Two `DefaultHasher` disallowed-type warnings in `telos-ast/tests/module_functions.rs` (lines 1 and 17). Not from this change. None from the new test file |
| `cargo test -p telos-ast` (`--no-fail-fast`) | lib 70 pass; `c4_migrate` 5 pass; `trait_syntax` 14 pass; `integration` 350 pass, 2 fail | The 2 failures are [F-009](issues/F-009-ast-snapshot-module-token.md). The 6 new `const_declarations` tests pass |
| `cargo test -p telos-semantic module_functions` | 6 pass | Run after the `function.method.is_const` fix |
| `cargo test -p telos-core --lib` | 315 pass, 3 fail | See the table below |
| `cargo test -p telos-core --test canonical-bootstrap-stack` | 1 pass | Re-run after the artifact rebuild; artifact hash unchanged |
| `cargo test -p telos-core --test cli-smoke` | 3 pass | |
| `cargo test -p telos-core --test core` | 318 pass, 93 fail, 2 still running | Cancelled at the user's request. Panic text was not printed, because the binary was killed before it finished |

Not run: the `telos-core` test targets after `core`, the full `telos-semantic` suite, `telos-repl`, and a workspace-wide `cargo test`.

## telos-core lib failures (3)

| Test | First message | Status |
|---|---|---|
| `modules::canonical_artifact::temporary_loaded_publication_allocation_census::temporary_current_loaded_publication_allocation_census` | `query census allocator boundary must be zero` (left `0`, right `434810`) | unreached. The [ARTF005 checkpoint](../../../../implementation/ARTF005-telosdoc-semantic-docsite/C1-semantic-docsite/CHECKPOINT.md) records this census failing on main tip `23a38e316`, under a different assertion. The global allocator counts other threads too, so parallel runs can disturb it |
| `modules::compile_session::tests::retained_random_fixture_replacement_publishes_current_source` | `GenericEvidenceLayout("missing runtime conformance recipe for semantic slot 0 ...")` | unreached. Matches a documented incident: [LANG007.C4.P4 stdlib-random](../../../../implementation/LANG007/LANG007.C4/LANG007.C4.P4/random/stdlib-random-implementation-incident.md) |
| `vm::bootstrap::tests::repeated_full_vms_reuse_global_compiler_work` | `left: 4`, `right: 1` (canonical link count) | unreached. The ARTF005 checkpoint records one failure and two passes, judged a load-dependent flake |

## telos-core `core` integration failures (93 so far)

Grouped by module prefix. Full names are in the appendix. Every row is **unreached**: the baseline has not been run, and panic text was not captured.

| Module prefix | Failed |
|---|---|
| `audit_probes` (algebraic literals, complex, math, fiber inspection) | 27 |
| `language` | 8 |
| `compiler_product_optimization` | 8 |
| `execution_family_runtime` | 7 |
| `core_outgoing_packs_completion` | 7 |
| `execution_depth_limits` | 5 |
| `compiler_declaration_dispatch` | 4 |
| `compiler_contract_metadata` | 4 |
| `execution_static_const` | 3 |
| `execution_send_arity` | 3 |
| `core_vector` | 3 |
| `core_persistent_hash` | 3 |
| `core_outgoing_packs` | 3 |
| `core_indexed_dict` | 2 |
| `core_collections` | 2 |
| `execution_compiler_authority` | 1 |
| `execution_binding_init` | 1 |
| `core_slice` | 1 |
| `core_ordered_set` | 1 |
| **Total** | **93** |

### What was checked

- **Stack overflow probe.** One `compiler_declaration_dispatch` test, run directly from the binary, overflowed its stack. Cargo sets `RUST_MIN_STACK = "33554432"` through `[env]` in [`.cargo/config.toml`](../../../../../.cargo/config.toml), and a direct run skips that. The probe was a setup error, not a finding. Run `telos-core` tests through cargo, or set the variable.
- **One panic captured.** `compiler_declaration_dispatch::test_dispatch_setter_name_put_value` fails with `cannot assign to 'const' field '_val' outside a constructor.` The test source uses bare `_val`, which is immutable under the current rules. See [F-008](issues/F-008-stale-field-mutation-tests.md).
- **Member `const` syntax.** The sampled failing tests do not use member `const`. `execution_static_const` uses top-level `const` bindings (`telos-core/tests/core/execution/static_const.rs:107`), a path this change does not touch.
- **Parser behavior.** The parser change alters only input that has `const` in an impl, trait, or class member position, or `const` on a field. Other member syntax parses as before.
- **Caveat.** The AST shape and the member signature hash changed, and the committed Universe artifact went stale. See [F-007](issues/F-007-universe-artifact-rebuilt.md).

## Appendix: failing names (`core` binary, 93)

```text
audit_probes::algebraic_literals::contextual_realization_preserves_side_effect_order
audit_probes::algebraic_literals::contextual_realization_survives_collection_pressure
audit_probes::algebraic_literals::native_imaginary_literals_and_basis_products_are_runtime_values
audit_probes::algebraic_literals::open_world_real_embedding_keeps_exact_user_target_type
audit_probes::algebraic_literals::scalar_basis_operand_orders_have_the_same_exact_value
audit_probes::complex::complex_elementary_families_match_independent_finite_references
audit_probes::complex::complex_elementary_finite_matrix_matches_independent_cut_and_small_references
audit_probes::complex::complex_elementary_scaled_and_branch_edge_discriminators
audit_probes::complex::complex_integer_and_principal_powers_preserve_exactness_and_zero_endpoints
audit_probes::complex::complex_nonfinite_and_signed_cut_cases_follow_the_backend_contract
audit_probes::complex::complex_scaled_elementary_functions_match_high_precision_references
audit_probes::fiber_inspection::fiber_state_inspection_during_yield
audit_probes::math::exact_combinatorics_handles_boundaries_and_arbitrary_precision
audit_probes::math::exact_combinatorics_rejects_invalid_domains_and_honors_resource_limits
audit_probes::math::float_representation_methods_and_stable_reductions_cover_boundaries
audit_probes::math::integer_math_covers_isqrt_boundaries_and_large_perfect_squares
audit_probes::math::integer_math_keeps_existing_limits_and_divides_before_multiplying
audit_probes::math::integer_math_respects_numeric_limits_in_intermediate_results
audit_probes::math::integer_math_satisfies_gcd_lcm_and_isqrt_laws_for_large_values
audit_probes::math::isqrt_rejects_negative_exact_inputs_with_argument_error
audit_probes::math::log_sum_exp_preserves_extreme_values_and_small_corrections
audit_probes::math::numerics_modules_compile_and_run_as_one_public_client
audit_probes::math::probability_helpers_normalize_extremes_without_replaying_or_mutating_inputs
audit_probes::math::probability_helpers_preserve_distinct_error_categories
audit_probes::math::public_statistics_family_applies_its_recipe_after_live_member_selection
audit_probes::math::special_functions_reject_invalid_domains_and_unrepresentable_log_results
audit_probes::math::statistics_mean_preserves_empty_input_error
compiler_contract_metadata::debug_mode_retains_contract_metadata
compiler_contract_metadata::release_mode_retains_contract_metadata_by_default
compiler_contract_metadata::release_mode_strips_contract_metadata_when_flagged
compiler_contract_metadata::unchecked_mode_strips_contract_metadata_by_default
compiler_declaration_dispatch::primitive_and_intrinsic_metadata_are_universe_only
compiler_declaration_dispatch::test_dispatch_setter_name_put_value
compiler_declaration_dispatch::test_dispatch_subscript_getter_and_setter
compiler_declaration_dispatch::test_subscript_getter_and_setter_do_not_trigger_duplicate_selector
compiler_product_optimization::escaped_block_preserves_runtime_type_environment_for_product_materialization
compiler_product_optimization::generic_anonymous_products_materialize_distinct_exact_runtime_types
compiler_product_optimization::nested_generic_product_recipe_instantiates_recursively
compiler_product_optimization::private_data_factory_has_representation_independent_optimization
compiler_product_optimization::specialized_generic_call_carries_environment_into_exact_product_construction
compiler_product_optimization::static_anonymous_products_compile_and_execute_through_program_path
compiler_product_optimization::tuple_and_record_exactness_ignores_representation_and_record_presentation_order
compiler_product_optimization::unprovable_anonymous_product_uses_dynamic_pack_route
core_collections::canonical_range_result_lowering_keeps_variant_identity
core_collections::p6_mutable_hash_families_preserve_callback_snapshot_and_gc_contracts
core_indexed_dict::indexed_dict_duplicate_result_preserves_state
core_indexed_dict::indexed_dict_invalid_index_result_preserves_state
core_ordered_set::ordered_set_duplicate_replace_is_atomic
core_outgoing_packs::dynamic_subscripts_respect_put_and_assignment_result
core_outgoing_packs::generic_spread_accepts_range_user_iterable_and_bounded_pipeline
core_outgoing_packs::positional_spread_captures_pack_for_tuple_unit_and_iterable_lanes
core_outgoing_packs_completion::computed_label_validation_precedes_its_value_expression
core_outgoing_packs_completion::duplicate_from_earlier_expansion_prevents_later_explicit_value
core_outgoing_packs_completion::labeled_and_complete_expansion_edge_errors_are_structured
core_outgoing_packs_completion::p3_pack_spreading_preserves_lanes_and_fuses_builders
core_outgoing_packs_completion::positional_spread_reuses_e3_at_the_actual_pack_site
core_outgoing_packs_completion::put_is_an_ordinary_subscript_label_and_rhs_stays_separate
core_outgoing_packs_completion::receiver_runs_first_spread_operand_runs_once_and_generic_spread_finishes_before_later_item
core_persistent_hash::persistent_hash_cv05_06_07_full_hash_collisions
core_persistent_hash::persistent_hash_cv14_15_callback_error_recovery
core_persistent_hash::persistent_hash_cv16_17_reentrant_read_and_forced_gc
core_slice::slice_buffer_cross_family_views_mutation_gc_and_representation_invariants
core_vector::explicit_vector_evaluates_elements_once_in_source_order_and_supports_zero_extent
core_vector::vector_fixed_and_exact_spread_construction_preserve_native_identity_and_order
core_vector::vector_read_iteration_equality_hash_and_conversion_surfaces_work
execution_binding_init::checked_global_traps
execution_compiler_authority::generated_constructor_marks_only_allocator_as_compiler_internal
execution_depth_limits::depth_error_is_an_ordinary_catchable_raise
execution_depth_limits::dnu_chain_trips_the_ph_counter_not_the_native_one
execution_depth_limits::native_reentry_is_bounded
execution_depth_limits::ph_call_depth_is_bounded
execution_depth_limits::traceback_survives_a_frame_that_executed_nothing
execution_family_runtime::captured_method_allows_subclass_layout_and_lexical_super
execution_family_runtime::captured_method_nested_native_block_preserves_foreign_layout_guard
execution_family_runtime::family_labeled_subscript_setter_keeps_tuple_and_rhs_lanes_separate
execution_family_runtime::make_family_compiles_pattern_object_without_punctuation_heuristic
execution_family_runtime::make_family_uses_explicit_exact_discriminator
execution_family_runtime::pattern_subscript_family_labeled_setter_preserves_tuple_and_rhs_lanes
execution_family_runtime::shape_aware_subscript_setter_reads_structural_and_rhs_lanes
execution_send_arity::cli_reports_oversized_send_as_a_single_compile_diagnostic
execution_send_arity::generated_constructor_with_256_fields_is_a_compile_error
execution_send_arity::ordinary_send_with_255_arguments_compiles_and_executes
execution_static_const::nested_static_arrays_are_frozen_through_aliases_and_survive_gc
execution_static_const::static_const_array_alias_stays_frozen_at_runtime
execution_static_const::static_const_array_does_not_become_a_stable_map_key
language::abstract_classes::abstract_class_construction_is_rejected
language::abstract_classes::subclass_with_unresolved_abstract_member_remains_abstract
language::algebraic_data_behavior::enum_root_direct_instantiation_remains_rejected
language::algebraic_data_execution::enum_root_instantiation_is_rejected
language::algebraic_data_pattern_context::pat_ctx_07_for_pattern_binds_each_item
language::associated_traits::concrete_associated_iterator_preserves_state_freshness_identity_and_exhaustion
language::associated_traits::direct_field_delegation_executes_as_ordinary_accessors
language::associated_traits::high_density_trait_conformance_stress_program_preserves_exact_evidence_and_runtime_results
```
