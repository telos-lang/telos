# feat-attributes verification record — 2026-11-23

## State

Branch: feat-attributes
Observed HEAD and local origin/feat-attributes: dade639ae8d4fb028af0c83624452307edabe840
Completion: partial; broad Rust test gates remain red.
Verification: affected and workspace builds pass; focused source tests pass; subsystem test suites expose unresolved failures.

A fresh git fetch origin was attempted but could not write .git/worktrees/feat-attributes/FETCH_HEAD because Git metadata is read-only in this session. The observed local tracking ref still points at the same SHA as HEAD; that is not a fresh remote check.

## Changes represented in this worktree

- Updated Archon source-fixture callers for the current package-version argument.
- Updated the portable opcode variant-count assertion for BuildFrozenArray.
- Corrected the SHA-1 package-acceptance fixture path and added its testkit dependency.
- Regenerated artifacts/universe.telosc with the canonical universe ensure command after the modified Writer source made the checked-in artifact stale.
- Preserved the added infra and URL package work and corresponding lockfile changes.
- Added this verification record.

The first affected-crate build identified six source-fixture test call sites still using the old function signatures. Each call now supplies the package version (0.1.0 in these fixtures). The portable opcode test count was 142 while the enum now has 143 variants, including BuildFrozenArray. The package acceptance test also referenced a removed UUID fixture path and created no testkit dependency for the included test source; both were corrected.

## Commands and results

| Command or check | Result |
|---|---|
| cargo +nightly-2026-07-10 --config 'build.rustc-wrapper=""' build -p telos-compiler-artifact -p telos-modules -p telos-semantic -p telos-core -p archon --all-targets | PASS |
| cargo +nightly-2026-07-10 --config 'build.rustc-wrapper=""' build --workspace --all-targets | PASS |
| cargo +nightly-2026-07-10 --config 'build.rustc-wrapper=""' run -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc | PASS; artifact refreshed from current Writer source |
| cargo +nightly-2026-07-10 test -p archon --test source_tests | PASS, 5 passed |
| cargo +nightly-2026-07-10 test -p telos-compiler-artifact --no-fail-fast | FAIL, 6 tests failed across 3 test binaries |
| strict cargo +nightly-2026-07-10 test -p telos-core --lib --no-fail-fast with TELOS_UNIVERSE_ARTIFACT_STRICT=1 and TELOS_UNIVERSE_SOURCE=embedded | FAIL, 476 passed, 14 failed |
| strict cargo +nightly-2026-07-10 test -p telos-modules --no-fail-fast with the same environment | FAIL, 16 tests failed across 11 test binaries |
| cargo +nightly-2026-07-10 test -p telos-semantic --no-fail-fast | FAIL: library 622 passed/3 failed; integration 2446 passed/167 failed/23 ignored; product-request 6 passed/1 failed |
| cargo +nightly-2026-07-10 test -p archon --no-fail-fast | FAIL/incomplete: library 93 passed/2 failed; five system_host tests were blocked by loopback permission; the vertical target did not produce a completion summary |
| source/artifact SHA-1 package acceptance test after artifact refresh | FAIL before execution: source Universe analysis emitted the diagnostics listed below |
| ARCHON_TOOLCHAIN=<worktree> target/debug/archon test --manifest-path packages/infra/Archon.toml | PASS, 1 passed |
| ARCHON_TOOLCHAIN=<worktree> target/debug/archon check --manifest-path packages/url/Archon.toml | PASS |
| ARCHON_TOOLCHAIN=<worktree> target/debug/archon build --manifest-path packages/url/Archon.toml | PASS |
| ARCHON_TOOLCHAIN=<worktree> target/debug/archon test --manifest-path packages/url/Archon.toml | PASS, 0 tests; URL currently declares no test targets |
| git diff --check | PASS |
| rustfmt --check on the three changed Rust files | PASS after formatting the changed call site |
| cargo +nightly-2026-07-10 fmt --all -- --check | FAIL on formatting differences in untouched repository files; broad formatting was not applied |

Rust test commands used the pinned nightly with empty RUSTFLAGS and RUSTC_WRAPPER; the strict core/modules runs also set TELOS_UNIVERSE_ARTIFACT_STRICT=1 and TELOS_UNIVERSE_SOURCE=embedded.

The stale-artifact run from before the canonical refresh is superseded and is not counted here. The fresh strict core and modules runs still fail after the artifact digest is current.

The URL check and build exit successfully, but they do not validate the new split source files: packages/url/src/.telos and packages/url/src/reference.telos are empty, and the root does not expose the split modules. The existing url.telos monolith remains alongside partially split declarations. Treat URL package integration as unfinished despite the successful no-op-level check/build. The infra integration test, by contrast, executed and passed one test.

## Failure classification

"Stale syntax/fixture" below means the test reaches a parser error or references a removed fixture path. "Compatibility" means the test expectation or encoded fixture targets an older schema, API, catalog, or diagnostic contract. Remaining assertion failures are classified as likely defects in the compiler, semantic analyzer, artifact layer, or runtime; they are not claimed to have been introduced by this worktree diff. No clean-predecessor comparison was performed, so provenance as a regression versus an existing branch failure is unresolved.

### Stale syntax and moved fixture paths

These fail before testing the intended product behavior:

- Semantic integration syntax:
- semantic::capabilities::generics::universe_future_preserves_payload_types_through_async_map_then_and_await
- semantic::capabilities::generics::universe_future_rejects_incompatible_settlement_chaining_and_recovery
- semantic::documentation::signature_projection_preserves_unknown_declared_state
  The two Future fixtures put static imports outside the dependency preamble. The documentation fixture omits explicit method parameter types.
- Module parser/workspace fixtures:
- parsed_module_caching_and_interface_projection
- project_edits_reuse_resolved_project_and_module_identity
- workspace_root_reset_rebuilds_project_graph_and_preserves_open_overlay
  The parse-cache fixture omits parameter types; the two workspace fixtures omit explicit method result annotations.
- Module package fixtures with obsolete paths:
- nanoid_root_preserves_the_tagged_id_declaration_identity
- uuid_package_and_conformance_sources_parse_and_export
  Both fail with "No such file or directory": the UUID test still expects its old tests/src tree, and the NanoID identity test points at a missing authored source file.

### Compatibility and expectation drift

- Four finalized-runtime-read tests use schema-18 metadata records missing the required parameter roles, declared returns, static-call contracts, and callable modifiers. These are stale metadata fixtures/schema compatibility failures:
- compiler::lib::expr::finalized_runtime_read_tests::generic_and_cross_module_functions_execute_through_resolved_invocation_lane
- compiler::lib::expr::finalized_runtime_read_tests::module_behavior_holder_and_projection_methods_dispatch_dynamically
- compiler::lib::expr::finalized_runtime_read_tests::module_functions_execute_with_hidden_receiver_and_module_expression
- compiler::lib::expr::finalized_runtime_read_tests::self_inside_module_function_or_nested_block_is_rejected_by_compiler
- The random fixture and secure-random test use an API shape that current Universe sources reject (seed/type mismatches and missing SecureRandom.bytes). Treat these as fixture/API compatibility failures until the fixture is updated and the intended injection path is re-exercised:
- modules::compile_session::tests::retained_random_fixture_replacement_publishes_current_source
- primitive::random::tests::secure_random_injected_failure_is_lifted_to_source_entropy_error
- modules::semantic_lowering::tests::contextual_realization_prerequisite_projection_fails_closed_outside_assumed_forwarding reaches a different fail-closed diagnostic than its asserted text. This is an expected-contract/diagnostic compatibility mismatch; the semantic contract still needs review.
- semantic::capabilities::traits::user_static_domain_trait_binder_is_targeted_and_not_published_as_trait_evidence expects a targeted unsupported-domain diagnostic but receives a different diagnostic set. This is a semantic diagnostic contract mismatch; verify the accepted diagnostic before changing the test.
- artifact_manifest_covers_every_snapshot_field reports 48 fields versus an expected 47. The test inventory is stale if the new field is intentional; confirm manifest coverage before changing the count.
- The two V8 schema tests fail legacy compatibility expectations:
- proof_predicate_op_round_trips_in_schema_v10_and_validates_goal_closure
- static_budget_kinds_round_trip_in_schema_v9_and_v8_keeps_its_old_tag_set
- lockfile::tests::v1_lockfile_roundtrips_deterministically expects the V1 checksum field while the encoder emits source-digest; this is a V1 compatibility failure.
- The three semantic golden tests listed later are golden diagnostic compatibility failures.
- Four builtin_catalog failures and the Universe canonical-source/provider failures show disagreement between current source exposure/catalog data and test expectations. These are catalog/source compatibility discrepancies, not syntax errors; check the effective Universe catalog contract before changing either side.

### Artifact validation and codec defects

These assertions show malformed input being accepted or authority checks being bypassed. Enum requirement rows also fail a normal encode/decode round trip:

#### Malformed metadata and authority validation defects

- associated_denotation_rejects_member_without_primary_owner_authority
- behavioral_family_capture_requires_conditional_member_authority
- metadata_wire_decode_rejects_invalid_envelope_before_materialization
#### Codec round-trip defect

- enum_requirement_rows_round_trip_all_statuses_and_source_order

### Core/compiler/runtime defects

These failures demonstrate behavior or invariants that do not hold in the current run:

- heap::persistent_hash::tests::object_slot_size_is_unaltered
- modules::canonical_artifact::temporary_loaded_publication_allocation_census::temporary_current_loaded_publication_allocation_census
- modules::compile_session::tests::retained_fixture_mode_transitions_preserve_the_selected_execution_policy
- modules::universe_artifact_store::incremental_regressions::s4_universe_warm_modes_match_cold
- primitive::route_reflection::tests::dynamic_method_reflects_its_captured_route_and_kind
- typing::descriptor_project::tests::every_reifiable_metadata_type_round_trips
- vm::bootstrap::tests::repeated_full_vms_reuse_global_compiler_work
object_slot_size_is_unaltered measured 56 bytes against the asserted 48-byte invariant. The retained-mode test reports a ready hierarchy dependency that was not validated for the current semantic revision. The allocation census exceeds its assertion budget. Route reflection observes Native where it expects Primitive; descriptor projection lacks a stable runtime declaration for CallKey; repeated VM bootstrap cannot obtain runtime membership evidence; and the S4 warm/incremental artifact differs from cold analysis.

### Module source, resolver, and identity failures

#### Universe catalog/source exposure compatibility

- bcat_02_reflection_exposed_children_in_nodes
- bcat_05_load_interface_selector_exports_selector
- bcat_08_root_alias_does_not_create_synthetic_declaration
- bcat_09_non_root_source_declarations_are_not_implicitly_exported
- test_universe_platform_children_are_packages
- universe_canonical_sources_match_catalog_and_have_valid_unlinked_interfaces
- universe_functional_sources_parse_and_export_typed_computations
#### Module graph, interface extraction, and virtual identity defects

- builtin_roots_are_packages_and_nested_nodes_have_stable_virtual_uris
- function_parameter_types_do_not_create_distinct_selectors
- test_module_resolver_universe_imports_use_source_exposure
- test_module_resolver_universe_relative_import_preserves_project_identity

The resolver failures report a Universe reflection module absent from the graph and a child not present in the exposed-root set. The selector test does not reject a same-selector collision across parameter types. The virtual-URI assertion maps selector at the Universe root instead of under reflection. These are current module graph/interface/identity failures or catalog-contract mismatches, not syntax failures.

### Semantic crate failures

Library tests:

- artifact::export::package_owned_identity_tests::module_function_route_dependencies_do_not_block_required_query_exports
- artifact::manifest::tests::artifact_manifest_covers_every_snapshot_field
- checker::context::tests::missing_module_method_records_exact_method_and_getter_routes
The query-export test lacks the required CallableSignature root; the checker dependency test omits the exact module behavior route. The manifest-count failure is described under compatibility drift.

The integration test binary had 167 failures. The three parser failures, one diagnostic-contract mismatch, and three golden snapshot failures are classified above. The remaining names are grouped below by subsystem and treated as semantic/compiler defects pending root-cause triage.
#### Incremental invalidation and cold-parity assertions (53)

- semantic::incremental::associated_types::cross_module_associated_binding_replacement_recomputes_consumer_and_matches_cold
- semantic::incremental::associated_types::incremental_delegated_backing_field_type_edit_refreshes_accessors_and_callers
- semantic::incremental::callable_dependencies::case_e_imported_linked_surface_change_recomputes_importer
- semantic::incremental::class_instantiation::incremental_products_agree_with_cold_after_modifier_and_implementation_edits
- semantic::incremental::declaration_authority::defining_source_preserves_canonical_allocator_contract_on_replay
- semantic::incremental::derived_conformance::derived_rule_incremental_matches_cold
- semantic::incremental::derived_conformance::trait_contract_edit_invalidates_derived_evidence
- semantic::incremental::fingerprints::constructor_products_refresh_when_deriving_and_field_defaults_change
- semantic::incremental::fingerprints::parent_constructor_product_change_revalidates_explicit_super_body
- semantic::incremental::generic_contracts::constructor_generic_bound_edit_invalidates_dependent_call_and_matches_cold
- semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present
- semantic::incremental::module_functions::f2_body_and_signature_edits_use_callable_products_and_preserve_exact_routes
- semantic::incremental::module_functions::f3_public_export_deltas_are_selector_exact_and_keep_internal_routes
- semantic::incremental::module_functions::f4_selector_rename_removal_collision_and_readdition_retire_exact_callables
- semantic::incremental::module_functions::f5_alias_retarget_changes_only_the_public_route_consumers
- semantic::incremental::module_functions::f6_whole_module_removal_purges_owned_route_products_before_readdition
- semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers
- semantic::incremental::pack_types::static_parameter_mode_edit_invalidates_definition_and_application
- semantic::incremental::product_stability::pa8_recomputed_stable_intermediate_allows_downstream_reuse
- semantic::incremental::product_stability::removed_module_removes_all_diagnostics
- semantic::incremental::product_stability::signature_edit_recomputes_exact_callers_and_reuses_unrelated_bodies
- semantic::incremental::product_stability::stable_intermediate_callable_product_stops_later_propagation
- semantic::incremental::product_stability::superclass_edit_recomputes_hierarchy_consumers_without_touching_unrelated_bodies
- semantic::incremental::query_ownership::body_query_ensures_canonical_signature_without_signature_prewarm
- semantic::incremental::recomputation_metrics::a6_cross_module_alias_relowers_when_provider_shell_changes
- semantic::incremental::recomputation_metrics::a6_high_fanout_recomputes_exact_consumers_not_reverse_importers
- semantic::incremental::recomputation_metrics::a6_high_fanout_unrelated_declaration_and_hierarchy_retain_existing_products
- semantic::incremental::recomputation_metrics::a6_incremental_cross_module_inheritance_cycle_matches_cold_analysis
- semantic::incremental::recomputation_metrics::cold_and_incremental_snapshots_have_presentation_parity_across_mutations
- semantic::incremental::recomputation_metrics::pa9_large_hierarchy_edit_isolates_unrelated_formal_products
- semantic::incremental::recomputation_metrics::production_module_delta_body_edit_reuses_structural_world
- semantic::incremental::record_rows::row_tail_kind_edit_invalidates_open_record_signature
- semantic::incremental::t12_6::t12_6_expansion_kind_mode_and_fixed_prefix_edits_match_cold_analysis
- semantic::incremental::t12_6::t12_6_unit_empty_record_alias_consumer_edit_matches_cold_analysis
- semantic::incremental::traits::class_side_requirement_edit_rebuilds_reused_conformance_module
- semantic::incremental::traits::inferred_trait_result_replaces_conformance_plans_and_rechecks_clients
- semantic::incremental::traits::invalidated_static_domain_trait_binder_retires_previous_header
- semantic::incremental::type_members::alias_and_static_case_signature_cycle_is_rejected_as_one_component
- semantic::incremental::type_members::associated_data_case_edit_invalidates_and_matches_cold_analysis
- semantic::incremental::type_members::associated_generic_static_case_signature_dependencies_join_the_cycle_graph
- semantic::incremental::type_members::associated_static_case_alias_uses_domain_catalog
- semantic::incremental::type_members::associated_static_case_payload_tracks_generic_owner_kind_edit_with_cold_parity
- semantic::incremental::type_members::associated_static_case_signature_edit_invalidates_and_matches_cold_analysis
- semantic::incremental::type_members::canonical_universe_intrinsic_type_members_match_evaluator_catalog
- semantic::incremental::type_members::inherent_impl_static_case_signature_edit_invalidates_and_matches_cold_analysis
- semantic::incremental::type_store_revisions::data_case_rename_invalidates_source_selection_and_preserves_unrelated_member
- semantic::incremental::type_store_revisions::nominal_binder_contract_edit_recomputes_variadic_alias_to_cold_parity
- semantic::incremental::workspace_indexing::alias_dual_relation
- semantic::incremental::workspace_indexing::delta_publication_covers_body_reference_presentation_and_removal
- semantic::incremental::workspace_indexing::ia1_import_product_root_is_retained_and_replaced_by_exact_delta
- semantic::incremental::workspace_indexing::large_production_workspace_keeps_all_four_delta_scenarios_scan_free
- semantic::incremental::workspace_indexing::missing_target_appears
- semantic::incremental::workspace_indexing::old_snapshot_survives_import_retarget
#### Type formation, capability, proof, and family behavior (56)

#### adts (2)

- semantic::adts::contextual_returns::bare_variant_without_an_independent_owner_remains_unresolved
- semantic::adts::existentials::exact_case_elimination_reopens_hidden_locals_without_changing_canonical_case

#### capabilities (19)

- semantic::capabilities::authority::unknown_initializer_allows_developer_annotation_to_supply_binding_knowledge
- semantic::capabilities::flow_loops::field_mutation_through_loop_preserves_contract
- semantic::capabilities::flow_loops::loop_fixpoint_preserves_mutated_integer_and_abrupt_edges
- semantic::capabilities::flow_loops::opaque_call_drops_narrow_field_refinement_to_validated_contract
- semantic::capabilities::generic_associated_constraints::associated_specialization_elaborates_to_conforms_and_equivalent
- semantic::capabilities::generics::generic_callable_return_inference_requires_exact_parameter_domain
- semantic::capabilities::generics::unsaturated_generic_constructors_are_cleanly_rejected_in_proper_type_positions
- semantic::capabilities::rest_contracts::rest_labeled_lane_preserves_labels_and_order
- semantic::capabilities::structural::explicit_impl_of_canonical_call_is_rejected
- semantic::capabilities::structural::explicit_impl_of_canonical_call_shape_is_rejected
- semantic::capabilities::structural::explicit_impl_of_canonical_intercepted_is_rejected
- semantic::capabilities::structural::explicit_impl_of_canonical_product_is_rejected
- semantic::capabilities::structural::explicit_impl_of_canonical_sum_is_rejected
- semantic::capabilities::structural::tuple_component_refutation_preserves_actual_product_fact
- semantic::capabilities::structural::tuple_supertype_annotation_preserves_specific_product_fact
- semantic::capabilities::surfaces::interceptor_conformance_satisfies_proxy_surface_bound
- semantic::capabilities::traits::source_universe_integer_constants_and_trait_defaults_publish_to_clients
- semantic::capabilities::traits::trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities

#### families (5)

- semantic::families::invocation::imported_family_member_body_revalidates_when_exported_contract_changes
- semantic::families::invocation::missing_qualified_module_value_export_invalidates_when_export_is_added
- semantic::families::invocation::module_value_exports_preserve_family_type_for_selective_and_qualified_calls
- semantic::families::invocation::qualified_module_calls_distinguish_unknown_exports_from_known_noncallables
- semantic::families::invocation::qualified_module_value_dependencies_follow_reads_not_import_seeding_or_shadowed_names

#### foundations (30)

- semantic::foundations::authority_boundaries::comparison_chain_uses_inherited_object_operator
- semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store
- semantic::foundations::authority_boundaries::user_object_name_is_not_universal_supertype
- semantic::foundations::canonical_call_application::binary_operator_checks_rhs_parameter_relation
- semantic::foundations::canonical_universe_source_hierarchy::b2_product_sum_placement_and_collection_elimination_subtyping
- semantic::foundations::canonical_universe_source_hierarchy::canonical_universe_error_subclasses_widen_without_erasing_expression_types
- semantic::foundations::canonical_universe_source_hierarchy::superclass_declared_later_in_the_module_publishes_before_its_subclass
- semantic::foundations::class_instantiation::a_single_arm_override_does_not_discharge_a_typed_route_requirement
- semantic::foundations::diagnostic_presentation::binding_mismatch_presentation_is_specialized_and_trace_is_deterministic
- semantic::foundations::diagnostic_presentation::record_row_lacks_unproven_presentation_is_stable_and_names_the_row_field
- semantic::foundations::diagnostics::explanation_refs_disambiguate_callable_local_ids
- semantic::foundations::exact_static_int::type_member_compatibility_inputs_canonicalize_exact_integers_and_survive_metadata
- semantic::foundations::expression_composition::incompatible_open_record_expansions_have_explicit_diagnostic
- semantic::foundations::expression_composition::map_expansion_does_not_fabricate_record_row
- semantic::foundations::final_name_authority::imported_missing_name_finalizes_and_incremental_export_changes_match_cold_analysis
- semantic::foundations::flow_graph::test_protocol_derived_iteration_typing_no_name_matching
- semantic::foundations::record_rows_field_keys::subtype_checks_fixed_keys_and_row_tails_against_key_domains
- semantic::foundations::semantic_correctness_regressions::expected_contract_blockage_reaches_expression_status
- semantic::foundations::static_constants::test_evaluation_controls_and_lkg
- semantic::foundations::static_values_pack::static_pack_storage_slicing_and_equality
- semantic::foundations::static_values_sequence::static_sequence_materialization_is_recursive_and_truthfully_deferred
- semantic::foundations::structural_classification::structural_universe_ids_match_canonical_universe_declarations
- semantic::foundations::type_annotations::scoped_record_row_type_fields_substitute_and_alpha_normalize
- semantic::foundations::type_annotations::variadic_generic_binders_derive_modes_kinds_and_reject_ambiguous_order
- semantic::foundations::type_members::intrinsic_type_member_source_products_match_the_evaluator_catalog
- semantic::foundations::type_members::record_fields_projection_preserves_exact_row_identity
- semantic::foundations::type_members::source_visible_complete_pack_lane_projections_keep_canonical_member_declarations
- semantic::foundations::type_members::symbolic_pack_maps_preserve_domain_and_source_member_identity
- semantic::foundations::type_model::artifact_parameter_type_rejects_mismatched_kind
- semantic::foundations::type_model::artifact_parameter_type_rejects_record_row_domain

#### impls (1)

- semantic::impls::bodies::class_indexer_match_publishes_callable_body_and_proven_resolution

#### Cross-module integration, metadata, source identity, execution, and workspace behavior (51)

#### advisory (3)

- semantic::integration::advisory::analysis::binding_attachment_incident_does_not_hide_expression_attachment
- semantic::integration::advisory::analysis::formal_projection_preserves_causal_invalidity_and_binding_contracts
- semantic::integration::advisory::analysis::module_function_duplicate_exact_selector_publishes_no_signature_while_others_publish

#### canonical_image (2)

- semantic::integration::canonical_image::canonical_formal_image_source_parity_and_provider_isolation
- semantic::integration::canonical_image::canonical_universe_has_only_deferred_module_metadata_errors_and_retains_unordered_shape_intrinsics

#### editor_type_hints (1)

- semantic::integration::editor_type_hints::source_index_retains_explicit_annotation_truth

#### imported_resolution (7)

- semantic::integration::imported_resolution::exported_global_and_top_level_binding_use_module_binding_target
- semantic::integration::imported_resolution::imported_alias_keeps_local_binding_and_separate_external_origin
- semantic::integration::imported_resolution::imported_associated_static_domain_retains_provider_owner_specialization
- semantic::integration::imported_resolution::imported_binding_use_resolves_to_exported_declaration_not_local_import_site
- semantic::integration::imported_resolution::imported_static_domain_case_publishes_provider_identity_before_runtime_rejection
- semantic::integration::imported_resolution::imported_static_domain_provider_edits_recompute_exact_consumer_and_match_cold
- semantic::integration::imported_resolution::module_import_read_resolves_to_canonical_module_target

#### metadata (7)

- semantic::integration::metadata::cross_module_inferred_callable_result_round_trips_as_compiler_inferred_metadata
- semantic::integration::metadata::legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains
- semantic::integration::metadata::metadata_publishes_stable_algebraic_phase_and_shape
- semantic::integration::metadata::parameter_mode_and_kind_metadata_round_trip_independently
- semantic::integration::metadata::scoped_record_row_lambda_keeps_kind_and_mode_separate_through_fingerprinting
- semantic::integration::metadata::snapshot_metadata_round_trip_preserves_static_alias_and_associated_term_identity
- semantic::integration::metadata::test_metadata_rejects_stale_alias_form_before_publication

#### native_conformance (1)

- semantic::integration::native_conformance::test_native_surface_conformance

#### phase_evidence (5)

- semantic::integration::phase_evidence::analyzed_attribute_call_uses_canonical_external_callable_evidence
- semantic::integration::phase_evidence::attribute_argument_selected_callable_emits_external_owner_requirement
- semantic::integration::phase_evidence::for_loop_lowering_projects_error_read_even_for_binding_pattern
- semantic::integration::phase_evidence::invariant_runtime_requirements_follow_the_selected_execution_mode
- semantic::integration::phase_evidence::loop_control_error_reads_match_materialized_trap_paths

#### record_row_polymorphism (2)

- semantic::integration::record_row_polymorphism::repeated_row_parameter_conflict_is_rejected
- semantic::integration::record_row_polymorphism::row_conflict_message_does_not_expose_solver_variables

#### result_callbacks (1)

- semantic::integration::result_callbacks::result_callback_apis_accept_positional_closures

#### self_formation (1)

- semantic::integration::self_formation::declaration_generics_parameterize_class_side_templates

#### source_index (5)

- semantic::integration::source_index::canonical_tuple_intrinsic_impl_member_publishes_through_associated_surface
- semantic::integration::source_index::product_expansion_parameters_and_record_remainders_have_source_targets
- semantic::integration::source_index::published_module_body_analysis_attaches_bindings_through_source_index
- semantic::integration::source_index::type_data_and_associated_type_data_publish_static_domain_and_case_targets
- semantic::integration::source_index::universe_numbers_runtime_binding_attaches_to_its_module_source_site

#### static_callable_execution (3)

- semantic::integration::static_callable_execution::a_relation_operand_of_or_runs_its_own_checked_call
- semantic::integration::static_callable_execution::int_operations_use_the_shared_floor_kernel
- semantic::integration::static_callable_execution::logical_operators_do_not_evaluate_a_short_circuited_rhs

#### static_definition_bodies (2)

- semantic::integration::static_definition_bodies::static_evaluator_executes_match_for_and_proof_predicates
- semantic::integration::static_definition_bodies::static_return_control_propagates_to_root_and_stops_at_call_boundaries

#### static_recursive_evaluation (3)

- semantic::integration::static_recursive_evaluation::iterative_static_type_pack_algorithm_uses_checked_mode_and_finite_arguments
- semantic::integration::static_recursive_evaluation::iterative_static_type_pack_count_scales_with_entry_count
- semantic::integration::static_recursive_evaluation::query_dependent_static_applications_are_not_memoized

#### workspace (5)

- semantic::integration::workspace::alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms
- semantic::integration::workspace::deterministic_fresh_store_analysis_matches_structurally
- semantic::integration::workspace::workspace_constructor_and_cross_module_dispatch_inference
- semantic::integration::workspace::workspace_generic_class_and_callable_signature_publication
- semantic::integration::workspace::workspace_multi_module_linking_resolution_and_cycles
#### Top-level integration helpers

- canonical_parameter_advisory::constructor_argument_transfer_uses_public_canonical_parameter_identity
- export_invalidation::test_previously_missing_public_name_appears_invalidates_consumer
- export_invalidation::test_reexport_retargeting_invalidates_exact_consumer

#### Golden snapshot compatibility failures (3)

- semantic::golden::golden_07_unknown_authority
- semantic::golden::golden_13_reflection_boundary
- semantic::golden::type_diagnostics::rich_diagnostic_a_constructor_binding_mismatch_keeps_constructor_self_chain
The separate semantic product-request test fails canonical constructor-source attachment:

- constructor_body_bindings_attach_to_the_canonical_source_callable
This is a source identity/publication defect.

### Environment-only failures

Archon's six loopback-host tests cannot bind a local server in this environment; each reports PermissionDenied: Operation not permitted. They are not evidence of compiler/runtime failures:

- catalog_replace_and_session_limits_and_close_lifecycle
- cell_eval_idempotency_conflict_budget_recovery_and_passive_runtime_inspection
- cli::documentation_server_tests::static_server_ignores_a_nonblocking_preconnection_without_a_request
- runtime_truncation_limits_set_explicit_flags
- security_matrix_enforces_loopback_host_origin_cookie_csp_limits_and_traversal
- static_world_zero_execution_duplicate_names_queries_and_products
### SHA-1 source/artifact acceptance failure

modules_package_acceptance::sha1_known_answer_vectors_execute_on_source_and_artifact_vms fails before artifact execution while analyzing the source Universe. Diagnostics include unsupported user-defined static trait domains / missing associated type member Source; underconstrained Option::None and missing Result::None; and route-coverage failure for +(from). This is a source semantic/runtime contract issue, not the initial testkit import setup: the temporary project declares testkit and uses the live packages/uuid/tests/sha1.telos path.

## Tests not run or incomplete

- Workspace cargo test --workspace --all-targets was not run after focused gates failed.
- Full telos-core integration targets and the handoff's complete required package matrix were not run.
- Archon tests/vertical.rs started but did not emit a final result summary; treat it as incomplete.
- scripts/verify.sh --full, release builds, workspace Clippy, and full nextest certification were not run.
- No clean-predecessor test comparison was run.

## Commit and push status

No commits were created and no push was attempted. Git fetch failed when it could not write FETCH_HEAD. Git add failed because it could not create index.lock. Both failures come from the read-only .git area, which also protects the index and refs. The intended commit boundaries remain:

1. Source-fixture API and package-acceptance corrections.
2. Opcode count correction.
3. Universe Writer source plus canonical artifact refresh.
4. Infra package and workspace lock update.
5. URL package refactor and workspace lock update.
6. This verification record.

The worktree therefore remains dirty. A session with writable Git metadata is required to create those commits, push feat-attributes, and confirm a clean tree.
