# Gate partial run on `next` at `ff67c633e` (2026-11-20)

**Purpose:** record every failure observed while checking whether the 14 unpushed commits (`edebe28eb`..`ff67c633e`) were publish-ready.
**Status:** partial. The semantic lane was stopped at the user's request, `telos-core` and `archon` lanes in the custom gate never started, and no baseline comparison was run, so **no failure below is marked pre-existing**. Index: [README](README.md).
**Related ledgers:** [F-003 / 2026-10-26 semantic full run](2026-10-26-semantic-full-run.md) (50 failures then; 82 seen here before the run stopped, so the set is larger or has drifted).

## Environment and commands

- Host macOS arm64, `nightly-2026-07-10`, debug profile. Cargo `-j 2`, `RUST_TEST_THREADS=2` (a cap below the 4 in README).
- `scripts/verify.sh` was **not** used: it runs nextest at full parallelism. Lanes were run by hand from a scratchpad script instead:
  `native-surface-gen --check`, `cargo clippy --workspace --all-targets`, `cargo doc --no-deps` (with `RUSTDOCFLAGS=-D warnings`, for `archon`, `telos-core`, `telos-semantic`, `telos-compiler-artifact`, `telos-native-surface`), `cargo test --doc` on the same four crates, then `cargo test --no-fail-fast` for `telos-compiler-artifact`, `telos-semantic`.
- Earlier runs on the same tree: `archon test` for testkit, hypothesis, slotmap, weave; `cargo test -p archon --lib`; `cargo test -p archon --test vertical`; `cargo test -p telos-core --test core floor_census`.

## Passing

| Lane | Result |
|---|---|
| `telos-native-surface-gen --check` | pass, 499 primitive declarations |
| `cargo clippy --workspace --all-targets` | exit 0, 325 warnings (6 on lines added by the series, all `result_large_err` in `archon/src/cli.rs`) |
| doctests (`archon`, `telos-core`, `telos-semantic`, `telos-compiler-artifact`) | pass |
| testkit | 54 passed |
| hypothesis | 83 passed |
| slotmap | 3 passed |

## Failures

Status key as in README. Every row is **open, unattributed** unless stated.

### G-1. `telos-compiler-artifact` tests: 6 failed

| Target | Test |
|---|---|
| `metadata_test` | `metadata_wire_decode_rejects_invalid_envelope_before_materialization` (`metadata_test.rs:271`, decode of the encoded section did not return an error) |
| `semantic_world_callable_analysis_test` | `associated_denotation_rejects_member_without_primary_owner_authority` (`:1750`, "an associated surface cannot invent a primary variant declaration"), `behavioral_family_capture_requires_conditional_member_authority`, `static_budget_kinds_round_trip_in_schema_v9_and_v8_keeps_its_old_tag_set`, `proof_predicate_op_round_trips_in_schema_v10_and_validates_goal_closure` |
| `semantic_world_enum_requirements_test` | `enum_requirement_rows_round_trip_all_statuses_and_source_order` |

The series changed only `container.rs`, `digest.rs`, `header.rs`, `lib.rs`, `section.rs` (additive `TEST_CATALOG` bit and section) and added `test_catalog.rs`. These tests concern semantic-world and metadata rows. Not confirmed against the baseline `edebe28eb~1`.

### G-2. `telos-semantic` tests: 82 failed before the run was stopped

- `--lib`: 2 failed, 598 passed.
  - `artifact::export::package_owned_identity_tests::module_function_route_dependencies_do_not_block_required_query_exports`
  - `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes`
- `--test semantic`: 80 failed before stop (target did not finish; true count is at least this). The same target contains the F-003 failures. Grouped by module: 
`canonical_parameter_advisory` 1, `semantic::adts` 2, `semantic::capabilities` 21, `semantic::documentation` 1, `semantic::families` 3, `semantic::foundations` 28, `semantic::golden` 3, `semantic::impls` 1, `semantic::incremental` 20.

The full list is in the appendix. `telos-semantic` is not touched by most of the series; it did change `testing_attribute.rs`, `attribute_analysis.rs`, `diagnostic.rs`, `session.rs` and `lib.rs` (T1 `@test` checks). Not confirmed against the baseline.

### G-3. `archon`

| Target | Result | Detail |
|---|---|---|
| `--lib` | 88 passed, 1 failed | `lockfile::tests::v1_lockfile_roundtrips_deterministically`: code writes `checksum`, test expects `source-digest`. `archon/src/lockfile.rs` is not in the series. |
| `--test vertical` | 17 passed, 4 failed | `doc_build_generates_the_modern_site_in_package_local_state`, `doc_dependencies_emits_a_bundle_for_every_resolved_package`, `doc_no_universe_omits_the_toolchain_universe`: `vite: command not found`, `node_modules` missing (environment). `resolution_and_selection_failures_stop_before_the_compiler`: `archon build` with no toolchain exits 0, test expects 1 (`vertical.rs:401`); `ARCHON_TOOLCHAIN` was empty. The series did not touch toolchain selection. Not confirmed against baseline. |
| `--test workspace` | not run | cargo stopped after the vertical failures. |

### G-4. `telos-core`

`object_model_invariants::floor_census_matches_installed_bindings` failed (`invariants.rs:1275`). Census-only: `Any#perform(_,***)`, `Behavior#superclass=(_)`, `Class#+(_)`, `Fiber#call(_)`, `Fiber#try(_)`, `Function#callWith(_)`, `Method#selector`, `Number#%/*/**/+/-/(/)/~/`, `Number class#call()/call(_)`. Installed-only: `Any#send(_,***)`, `Any#send(message)`, `Behavior#effectiveMethods`, `Fiber#call(with)`, `Fiber#try(with)`, `Function#call(with)`, `Method#attributes()`, `Method#declarationRoute`, `Method#isConst`, `Method#isFinal`, `Method#kind`, `Method#signature`. None is a `System.hostVariable`/`hostEmit` binding added by the series. The rest of the `telos-core` suite was not run in this gate (a prior checkpoint records six other `--test core invariants` failures).

### G-5. `cargo doc` with `-D warnings`

Fails for `archon` and `telos-core`: unresolved links (`dependencies`, `BufferObject`, `PersistentKeyedObject`), public docs linking to private items (`map`, `mut_map`, `message`, `mut_set`, `set`, `uri`, `control_stack`), redundant explicit link targets. None is on a line the series added (checked by intersecting diagnostics with added line ranges). Also seen: `telos-compiler-artifact/src/executable/semantic.rs:367` "unused doc comment". The project convention (CLAUDE.md) is a clean `cargo doc`, so this is open.

### G-6. weave stress timeout

`runtime::weave-stress::a memo store never exceeds its capacity under key churn` hits the 120s per-case timeout in a debug build (5000 memoized proxy calls). 86 of 87 weave cases pass. Cause not investigated; not checked in release.

### G-7. Language note

`String == String` does not type-check (`argument at position 1 does not match expected parameter type 'other'`); existing tests use `not (a != b)`. Not investigated.

## How to finish

1. Pick a baseline commit (`edebe28eb~1`), create a detached worktree with its own `target/`, run G-1, G-3 (`resolution_and_selection…`), G-4 and the two lib failures of G-2 there. Mark rows **pre-existing** only on a matching failure.
2. Run the rest of the gate: `cargo test -p telos-core`, `cargo test -p archon --test workspace`.
3. Resume `cargo test -p telos-semantic --test semantic -- --skip ordinary_float_horner_expression_is_stack_safe_without_realization` to completion (F-002 skip).
4. Install `node_modules` under `apps/telos-docs` before judging the three doc-build failures.

## Appendix: failing semantic test names (partial run)

`--lib`:

- `artifact::export::package_owned_identity_tests::module_function_route_dependencies_do_not_block_required_query_exports`
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes`

`--test semantic` (stopped before completion):
- `canonical_parameter_advisory::constructor_argument_transfer_uses_public_canonical_parameter_identity`
- `semantic::adts::contextual_returns::bare_variant_without_an_independent_owner_remains_unresolved`
- `semantic::adts::existentials::exact_case_elimination_reopens_hidden_locals_without_changing_canonical_case`
- `semantic::capabilities::authority::unknown_initializer_allows_developer_annotation_to_supply_binding_knowledge`
- `semantic::capabilities::flow_loops::field_mutation_through_loop_preserves_contract`
- `semantic::capabilities::flow_loops::loop_fixpoint_preserves_mutated_integer_and_abrupt_edges`
- `semantic::capabilities::flow_loops::opaque_call_drops_narrow_field_refinement_to_validated_contract`
- `semantic::capabilities::generic_associated_constraints::associated_specialization_elaborates_to_conforms_and_equivalent`
- `semantic::capabilities::generics::generic_callable_return_inference_requires_exact_parameter_domain`
- `semantic::capabilities::generics::universe_future_preserves_payload_types_through_async_map_then_and_await`
- `semantic::capabilities::generics::universe_future_rejects_incompatible_settlement_chaining_and_recovery`
- `semantic::capabilities::generics::unsaturated_generic_constructors_are_cleanly_rejected_in_proper_type_positions`
- `semantic::capabilities::rest_contracts::rest_labeled_lane_preserves_labels_and_order`
- `semantic::capabilities::structural::explicit_impl_of_canonical_call_is_rejected`
- `semantic::capabilities::structural::explicit_impl_of_canonical_call_shape_is_rejected`
- `semantic::capabilities::structural::explicit_impl_of_canonical_intercepted_is_rejected`
- `semantic::capabilities::structural::explicit_impl_of_canonical_product_is_rejected`
- `semantic::capabilities::structural::explicit_impl_of_canonical_sum_is_rejected`
- `semantic::capabilities::structural::tuple_component_refutation_preserves_actual_product_fact`
- `semantic::capabilities::structural::tuple_supertype_annotation_preserves_specific_product_fact`
- `semantic::capabilities::surfaces::interceptor_conformance_satisfies_proxy_surface_bound`
- `semantic::capabilities::traits::source_universe_integer_constants_and_trait_defaults_publish_to_clients`
- `semantic::capabilities::traits::trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities`
- `semantic::capabilities::traits::user_static_domain_trait_binder_is_targeted_and_not_published_as_trait_evidence`
- `semantic::documentation::signature_projection_preserves_unknown_declared_state`
- `semantic::families::invocation::module_value_exports_preserve_family_type_for_selective_and_qualified_calls`
- `semantic::families::invocation::qualified_module_calls_distinguish_unknown_exports_from_known_noncallables`
- `semantic::families::invocation::qualified_module_value_dependencies_follow_reads_not_import_seeding_or_shadowed_names`
- `semantic::foundations::authority_boundaries::comparison_chain_uses_inherited_object_operator`
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store`
- `semantic::foundations::authority_boundaries::user_object_name_is_not_universal_supertype`
- `semantic::foundations::canonical_call_application::binary_operator_checks_rhs_parameter_relation`
- `semantic::foundations::canonical_universe_source_hierarchy::b2_product_sum_placement_and_collection_elimination_subtyping`
- `semantic::foundations::canonical_universe_source_hierarchy::canonical_universe_error_subclasses_widen_without_erasing_expression_types`
- `semantic::foundations::canonical_universe_source_hierarchy::superclass_declared_later_in_the_module_publishes_before_its_subclass`
- `semantic::foundations::diagnostic_presentation::binding_mismatch_presentation_is_specialized_and_trace_is_deterministic`
- `semantic::foundations::diagnostic_presentation::record_row_lacks_unproven_presentation_is_stable_and_names_the_row_field`
- `semantic::foundations::diagnostics::explanation_refs_disambiguate_callable_local_ids`
- `semantic::foundations::exact_static_int::type_member_compatibility_inputs_canonicalize_exact_integers_and_survive_metadata`
- `semantic::foundations::expression_composition::incompatible_open_record_expansions_have_explicit_diagnostic`
- `semantic::foundations::expression_composition::map_expansion_does_not_fabricate_record_row`
- `semantic::foundations::flow_graph::test_protocol_derived_iteration_typing_no_name_matching`
- `semantic::foundations::record_rows_field_keys::subtype_checks_fixed_keys_and_row_tails_against_key_domains`
- `semantic::foundations::semantic_correctness_regressions::expected_contract_blockage_reaches_expression_status`
- `semantic::foundations::static_constants::test_evaluation_controls_and_lkg`
- `semantic::foundations::static_values_pack::static_pack_storage_slicing_and_equality`
- `semantic::foundations::static_values_sequence::static_sequence_materialization_is_recursive_and_truthfully_deferred`
- `semantic::foundations::structural_classification::structural_universe_ids_match_canonical_universe_declarations`
- `semantic::foundations::type_annotations::scoped_record_row_type_fields_substitute_and_alpha_normalize`
- `semantic::foundations::type_annotations::variadic_generic_binders_derive_modes_kinds_and_reject_ambiguous_order`
- `semantic::foundations::type_members::intrinsic_type_member_source_products_match_the_evaluator_catalog`
- `semantic::foundations::type_members::record_fields_projection_preserves_exact_row_identity`
- `semantic::foundations::type_members::source_visible_complete_pack_lane_projections_keep_canonical_member_declarations`
- `semantic::foundations::type_members::symbolic_pack_maps_preserve_domain_and_source_member_identity`
- `semantic::foundations::type_model::artifact_parameter_type_rejects_mismatched_kind`
- `semantic::foundations::type_model::artifact_parameter_type_rejects_record_row_domain`
- `semantic::golden::golden_07_unknown_authority`
- `semantic::golden::golden_13_reflection_boundary`
- `semantic::golden::type_diagnostics::rich_diagnostic_a_constructor_binding_mismatch_keeps_constructor_self_chain`
- `semantic::impls::bodies::class_indexer_match_publishes_callable_body_and_proven_resolution`
- `semantic::incremental::associated_types::incremental_delegated_backing_field_type_edit_refreshes_accessors_and_callers`
- `semantic::incremental::callable_dependencies::case_e_imported_linked_surface_change_recomputes_importer`
- `semantic::incremental::declaration_authority::defining_source_preserves_canonical_allocator_contract_on_replay`
- `semantic::incremental::derived_conformance::trait_contract_edit_invalidates_derived_evidence`
- `semantic::incremental::fingerprints::parent_constructor_product_change_revalidates_explicit_super_body`
- `semantic::incremental::fingerprints::constructor_products_refresh_when_deriving_and_field_defaults_change`
- `semantic::incremental::generic_contracts::constructor_generic_bound_edit_invalidates_dependent_call_and_matches_cold`
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present`
- `semantic::incremental::module_functions::f2_body_and_signature_edits_use_callable_products_and_preserve_exact_routes`
- `semantic::incremental::module_functions::f3_public_export_deltas_are_selector_exact_and_keep_internal_routes`
- `semantic::incremental::module_functions::f4_selector_rename_removal_collision_and_readdition_retire_exact_callables`
- `semantic::incremental::module_functions::f5_alias_retarget_changes_only_the_public_route_consumers`
- `semantic::incremental::module_functions::f6_whole_module_removal_purges_owned_route_products_before_readdition`
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers`
- `semantic::incremental::pack_types::static_parameter_mode_edit_invalidates_definition_and_application`
- `semantic::incremental::product_stability::pa8_recomputed_stable_intermediate_allows_downstream_reuse`
- `semantic::incremental::product_stability::removed_module_removes_all_diagnostics`
- `semantic::incremental::product_stability::signature_edit_recomputes_exact_callers_and_reuses_unrelated_bodies`
- `semantic::incremental::product_stability::stable_intermediate_callable_product_stops_later_propagation`
- `semantic::incremental::product_stability::superclass_edit_recomputes_hierarchy_consumers_without_touching_unrelated_bodies`
