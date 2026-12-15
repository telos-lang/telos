# Semantic foundations: qualification and gap reconciliation

Scope: DOC-SEM-01 through DOC-SEM-03, baseline `50f88bba8` and the current
working tree, 2026-12-15. This ledger supplements the historical receipts in
the individual mechanisms. It does not replace language specifications or
certify the concurrent Stable Tuples implementation.

## Disposition of the initial gaps

| Gap | Reconciliation | Final evidence |
|---|---|---|
| Non-primary callable reconstruction | Both non-budgeted decoders use the shared suffix splitter | Four-codec roundtrip and malformed-suffix witness passed |
| Explanation identity allocation assumption | Revised witness uses actual expression references and shared arena-local coordinate | Fresh integration execution passed |
| Local stable key consumers | Reflection metadata consumer identified | Source inspection |
| Ambient owner authority | Explicit catalog and fallback metadata authority distinguished | Source inspection; complete importer authority audit separate |
| Snapshot/store handle distinction | Retain documented qualification boundary | Cross-store, revision and source-site witnesses passed |
| Effective variance enumeration | Suppress shadowed frozen keys; avoid false prefix rejection | Extended frozen binder witness passed |
| Variance epoch coverage | Advance on changed effective declaration-binder variance | New epoch witness passed |
| Frozen binder provenance | Document immutable versus refreshable records | Frozen/history and live provenance tests passed |
| Checker observation capture | Document immutable DB borrow, first-capture semantics, separate deferred collection and provider-specific fallback | Source inspection; full provider-coverage audit separate |
| Module ownership tracking | Document actual all-module predicate and specific owner exclusions | Canonical and legacy-path tracking witnesses passed |
| Rejected live publication | Add direct non-mutation witness | New database test passed |
| Typed absence and unavailable authority | Add direct typed/fingerprint-only/missing evidence witness | New database test passed |
| Immutable leaf and reverse journal | Add direct forward-only and rollback witness | New index test passed |

The implementation changes in this reconciliation are limited to callable
identity decoding and effective variance maintenance. New and revised tests
are separate from those behavioral changes. No scheduling or checker
observation semantics are changed; a broad exact-read enforcement change
would require a dedicated provider audit.

## Qualification procedure

Use the existing repository debug profile and configured sccache wrapper;
do not clear RUSTFLAGS. The installed sccache rejects explicit incremental
compilation (the initial incremental attempt failed); use CARGO_INCREMENTAL=0
for this qualification. The repository test stack setting is 33554432.

```sh
CARGO_INCREMENTAL=0 cargo test -p telos-semantic --lib --test semantic --no-run
CARGO_INCREMENTAL=0 RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -p telos-semantic --no-deps --document-private-items
```

Fresh execution status is recorded below. The previous direct executable
receipts remain historical and do not certify the current reconciliation.

## Current execution receipt

**Qualified for the selected mechanism scope.** Fresh compilation and all
54 selected witnesses passed; strict private-item Rustdoc generation passed
after fixing six unresolved links and three additional documentation warnings.

| Gate | Result | Receipt |
|---|---|---|
| Debug test build (no-run) | Pass | 1m 31s, including build-lock wait |
| Library executable | 31 passed, 0 failed | 24.67s; 827 filtered out |
| Integration executable | 23 passed, 0 failed | 113.99s; 2949 filtered out |
| Private-item Rustdoc, broken links denied | Pass | 26.40s; no warnings reported |
| Relative architecture links and trailing whitespace | Pass | All semantic Markdown and parent index |
| Tracked source/documentation diff whitespace | Pass | Targeted git diff --check |

The build emitted two fresh executables:
`target/debug/deps/telos_semantic-ad03c5ef84de9c59` and
`target/debug/deps/semantic-72f7307cefbaa030`. Both were executed with
`--exact --test-threads=1` and `RUST_MIN_STACK=33554432`.
Rustdoc generated `target/doc/telos_semantic/index.html`. Test binaries
precede only the final documentation-link fixes in this tranche; Rustdoc
was generated after those fixes. The initial build attempts encountered
sccache's incremental-compilation restriction and a test-only private
module import error; both were corrected before the successful build.

## Executed witness inventory

The following names and statuses are transcribed from the final test log.
They are exact libtest names, not approximate filters. To reproduce, build
with the command above, obtain the current executable paths from Cargo
output, and pass the listed names to the corresponding executable using
the same flags and stack setting.


### telos_semantic-ad03c5ef84de9c59

- `artifact::export::callable_analysis_status_tests::callable_owner_graph_round_trips_with_local_relocation` — pass
- `artifact::export::durable_numbering_tests::durable_numbering_requires_identity_authority_and_preserves_publishing` — pass
- `canonical_image::negative_fact_tests::type_store_and_static_value_store_prefix_and_fork_invariants` — pass
- `db::dependency::tests::immutable_leaf_evidence_survives_without_reverse_membership` — pass
- `db::dependency::tests::journal_restores_empty_absent_and_republished_rows` — pass
- `db::dependency::tests::reverse_journal_fan_in` — pass
- `db::transaction_tests::detached_observation_validation_distinguishes_current_stale_and_unavailable_authority` — pass
- `db::transaction_tests::observed_blocked_state_retains_wakeup_dependencies` — pass
- `db::transaction_tests::observed_publication_rejection_preserves_retained_state_and_edges` — pass
- `db::transaction_tests::recorded_publication_preserves_validation_and_error_precedence` — pass
- `db::transaction_tests::rollback_restores_query_products_dependencies_indexes_revision_and_scheduler` — pass
- `db::transaction_tests::same_revision_changes_revoke_transitive_validation_without_eviction` — pass
- `db::transaction_tests::typed_absence_is_not_missing_or_fingerprint_only_authority` — pass
- `identity::tests::conformance_callable_is_source_owned_without_declaration_owner` — pass
- `metadata::stable_identity::tests::source_callable_local_roundtrips_through_all_owner_codecs` — pass
- `routes::rest_domain_identity_tests::route_order_never_skips_distinct_rest_value_roles` — pass
- `types::store::artifact::artifact_owner_catalog_regressions::catalog_relocates_a_real_persistent_project_but_rejects_an_unlisted_module_owner` — pass
- `types::store::artifact::artifact_owner_catalog_regressions::frozen_family_roots_survive_reexport_and_overlay_extension` — pass
- `types::store::artifact::artifact_owner_catalog_regressions::frozen_parameter_selections_reexport_and_retire_by_reachability` — pass
- `types::store::artifact::artifact_owner_catalog_regressions::intersection_round_trip_is_relocation_stable_and_rejects_noncanonical_wire_forms` — pass
- `types::store::artifact::artifact_owner_catalog_regressions::parameter_value_classifiers_survive_type_graph_round_trip` — pass
- `types::store::artifact::artifact_owner_catalog_regressions::universe_owner_requires_explicit_module_authority_when_catalog_is_supplied` — pass
- `types::store::artifact::artifact_relocation_validation_tests::type_graph_import_rejects_duplicate_relocated_type_identity` — pass
- `types::store::tests::declaration_binder_variance_changes_advance_relation_authority` — pass
- `types::store::tests::empty_tuple_normalizes_to_unit` — pass
- `types::store::tests::nominal_interning_is_canonical` — pass
- `types::store::tests::open_kinded_lane_bottom_tail_normalizes_closed` — pass
- `types::store::tests::persistent_root_clone_shares_type_store_and_refreshes_provenance_locally` — pass
- `types::store::tests::reinterning_a_historical_parameter_meaning_reselects_its_binder` — pass
- `types::store::tests::type_parameter_value_classifier_participates_in_semantic_identity` — pass
- `types::store::tests::union_normalization_flattens_deduplicates_and_sorts` — pass

### semantic-72f7307cefbaa030

- `semantic::foundations::diagnostics::explanation_refs_disambiguate_callable_local_ids` — pass
- `semantic::foundations::identity_diagnostics::snapshot_identity_keeps_workspace_revision_and_store_domains_distinct` — pass
- `semantic::foundations::type_model::cross_store_identity_distinctness` — pass
- `semantic::foundations::type_model::proper_type_enforcement_and_kinds` — pass
- `semantic::foundations::type_model::store_qualified_type_reference_does_not_prove_snapshot_availability` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::legacy_universe_core_path_is_not_a_dependency_sentinel` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass
- `semantic::incremental::db::base::reverse_invalidation_reaches_full_dependency_closure_deterministically` — pass
- `semantic::incremental::db::incremental::record_dependency_rejects_ready_but_unvalidated_dependency` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::incremental::type_store_revisions::aggregate_where_kind_edit_reselects_historical_parameter_and_nominal_identity` — pass
- `semantic::incremental::type_store_revisions::distinct_workspace_sessions_have_distinct_snapshot_workspace_ids` — pass
- `semantic::incremental::type_store_revisions::generic_parameter_semantic_edits_version_ids_and_preserve_old_denotations` — pass
- `semantic::incremental::type_store_revisions::generic_parameter_source_moves_refresh_provenance_without_changing_semantic_identity` — pass
- `semantic::incremental::type_store_revisions::one_session_has_one_type_store_identity_across_revisions` — pass
- `semantic::incremental::type_store_revisions::retained_old_snapshot_preserves_type_denotation_after_later_revisions` — pass
- `semantic::integration::parameter_identity::callable_parameter_identity_connects_signature_binding_and_source_site` — pass
- `semantic::integration::source_index::source_site_identity_is_owner_qualified` — pass
- `semantic::integration::source_index::source_site_ref_rejects_stale_snapshot` — pass

## Qualification boundary and remaining investigations

All three documentation mechanisms are source-verified and qualified
against their selected witnesses. This is not a claim that all library and
integration tests were run. The working tree includes unrelated concurrent
implementation edits; the receipts refer to the specific build above,
not arbitrary subsequent revisions.

The ambient catalog-to-metadata fallback still requires a complete importer
authorization audit; the provider-specific observation policies require a
complete read-site coverage audit before asserting universal exact-read
completeness. Those are explicit future mechanisms, not failed selected
witnesses. No broad policy changes, release build, commit or staging were
performed in this reconciliation.


## DOC-SEM-04 — query publication qualification

Source baseline: `50f88bba8` plus the local worktree, 2026-12-15.
The query-publication tranche changed comments and architecture Markdown
only; the eight Rust files were compared against their immediate pre-edit
contents with comments removed. Existing worktree changes were preserved.

| Gate | Result |
|---|---|
| Fresh debug build | Pass; 1m 55s including shared build lock wait |
| Library tests | 23 passed, 0 failed; 45.50s |
| Integration tests | 12 passed, 0 failed; 6.85s |
| Strict private-item Rustdoc | Pass; generated private-item Rustdoc, broken links denied; 2m 05s including shared Cargo lock wait |
| Markdown links and whitespace | Pass |
| Targeted diff whitespace | Pass |

Reproduction: use the commands in the preceding qualification procedure
and the exact names below. The test executables were selected from Cargo's
successful build JSON, invoked with `RUST_MIN_STACK=33554432`,
`--exact --test-threads=2`. No release build was performed.

The 35 selected executions include overlap with the previous 54-witness
receipt; do not interpret their sum as 89 distinct tests.

### telos_semantic-ad03c5ef84de9c59

- `artifact::query_product_import::tests::publish_into_empty_db_topologically_orders_attribute_dependencies_and_rejects_anomalies` — pass
- `artifact::query_product_import::tests::static_constant_dependency_uses_immutable_fingerprint_without_local_product` — pass
- `canonical_image::tests::canonical_image_database_reads_are_immutable_leaves_across_local_rollback` — pass
- `canonical_image::tests::canonical_image_freeze_requires_commit_and_classifies_every_nonready_state` — pass
- `canonical_image::tests::canonical_image_freeze_closes_dependencies_and_local_discards_do_not_mutate_roots` — pass
- `checker::analysis::callable_analysis_status_tests::only_complete_callable_analysis_is_publishable` — pass
- `checker::analysis::callable_analysis_table_tests::callable_provenance_refresh_preserves_revision_and_rolls_back_attachment` — pass
- `db::transaction_tests::commit_keeps_candidate_database_roots` — pass
- `db::transaction_tests::observed_blocked_state_retains_wakeup_dependencies` — pass
- `db::transaction_tests::observed_publication_rejection_preserves_retained_state_and_edges` — pass
- `db::transaction_tests::product_owned_diagnostics_retire_with_their_query` — pass
- `db::transaction_tests::publication_changes_distinguish_equal_replacements_and_same_revision_transitions` — pass
- `db::transaction_tests::recorded_publication_preserves_validation_and_error_precedence` — pass
- `db::transaction_tests::rollback_restores_query_products_dependencies_indexes_revision_and_scheduler` — pass
- `db::transaction_tests::same_revision_changes_revoke_transitive_validation_without_eviction` — pass
- `db::transaction_tests::typed_absence_is_not_missing_or_fingerprint_only_authority` — pass
- `canonical_image::tests::external_query_catalogue_preserves_immutable_database_semantics_without_universe_identity` — pass
- `session::publication_tests::failed_fresh_publication_is_not_returned_as_authoritative_success` — pass
- `session::publication_tests::failed_static_value_candidate_restores_the_committed_store_root` — pass
- `session::publication_tests::cancellation_at_the_commit_boundary_keeps_the_previous_publication` — pass
- `session::publication_tests::operational_query_failures_keep_distinct_public_error_categories` — pass
- `session::publication_tests::image_backed_canonical_query_mismatch_fails_without_local_shadow` — pass
- `session::publication_tests::publication_phase_failures_restore_all_authoritative_session_roots` — pass

### semantic-72f7307cefbaa030

- `semantic::incremental::db::base::cancellation_and_budget_are_distinct_terminal_outcomes` — pass
- `semantic::incremental::db::base::callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing` — pass
- `semantic::incremental::db::base::declaration_shell_query_publishes_typed_product_and_reuses_it` — pass
- `semantic::incremental::db::base::stale_revision_cannot_publish_a_ready_product` — pass
- `semantic::incremental::db::base::purge_module_removes_last_known_good_products_and_edges` — pass
- `semantic::incremental::db::incremental::dependency_product_mismatch_is_never_ignored_for_specific_query_kinds` — pass
- `semantic::incremental::db::incremental::local_recompute_preserves_dependents_and_stable_products_stop_propagation` — pass
- `semantic::incremental::db::incremental::local_recompute_with_changed_product_keeps_dependent_cached_but_not_reusable` — pass
- `semantic::incremental::db::incremental::test_generic_reuse_validation_matrix` — pass
- `semantic::incremental::type_store_revisions::cancelled_update_preserves_last_known_good` — pass
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers` — pass
- `semantic::incremental::type_store_revisions::publication_effects_distinguish_initial_graph_build_from_body_edit` — pass


Scope limitation: these receipts qualify the selected publication
mechanisms, not arbitrary use of low-level mutation APIs, all provider
read coverage, complete artifact authorization or crash durability.


## DOC-SEM-05 — type knowledge and evidence qualification

Source baseline: `50f88bba8` plus local worktree, 2026-12-15.
The tranche changed architecture Markdown and comments only. All eleven
source files were compared against their immediate pre-edit content with
comments removed, preserving concurrent implementation changes.

| Gate | Result |
|---|---|
| Debug test build | Pass; 1m 55s including shared Cargo lock wait |
| Library tests | 25 passed, 0 failed; 0.05s |
| Integration tests | 37 passed, 0 failed; 9.39s |
| Strict private-item Rustdoc | Pass; 1m 16s including shared Cargo lock wait |
| Markdown relative links and whitespace | Pass |
| Targeted diff whitespace | Pass |

The successful Cargo build reported the following executable dispositions:
- `telos_semantic-ad03c5ef84de9c59`: up-to-date (Cargo fresh)
- `semantic-72f7307cefbaa030`: rebuilt (Cargo fresh=false)


The exact executables from the build receipt were used with
`RUST_MIN_STACK=33554432` and `--exact --test-threads=2`.
The library target need not be rebuilt when Cargo determines it is
up-to-date; this receipt does not assert that both executables were rebuilt.
The 62 selected witnesses include overlap with earlier qualification
tranches, not necessarily 62 new or distinct tests across the entire program.
No release build was performed.

### telos_semantic-ad03c5ef84de9c59

- `checker::analysis::tests::clean_normal_return_fact_preserves_knowledge_for_publication` — pass
- `checker::analysis::tests::invalid_normal_return_fact_suppresses_recovery_knowledge_for_publication` — pass
- `artifact::import::tests::callable_type_knowledge_import_budgets_owned_names_and_rolls_back` — pass
- `checker::causal::tests::join_is_idempotent_and_preserves_multiple_roots` — pass
- `checker::causal::tests::suppression_requires_non_clean_cause` — pass
- `checker::binding::binding_control_tests::reconcile_binding_contract_with_control_preserves_cancelled_and_budget` — pass
- `checker::flow::transfer::transfer_control_tests::apply_predicate_with_control_preserves_cancelled_and_budget_exceeded` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_prefer_lexical_paths` — pass
- `generic_evidence::refinement_tests::branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts` — pass
- `generic_evidence::refinement_tests::lexical_equality_is_congruent_through_applied_type_arguments` — pass
- `generic_evidence::refinement_tests::lexical_subtype_assumption_is_directional_and_respects_equivalence` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_cancellation_and_budget_exhaustion` — pass
- `signature::tests::published_return_knowledge_source_annotation_is_assumed_until_satisfied_established` — pass
- `signature::tests::published_return_term_preserves_declared_term` — pass
- `types::evidence::required_composition_tests::evidence_status_meet_is_commutative_and_idempotent` — pass
- `types::evidence::required_composition_tests::evidence_status_meet_is_weakest_support` — pass
- `generic_evidence::refinement_tests::refine_type_keeps_parameter_cycles_symbolic_and_owner_facts_isolated` — pass
- `types::evidence::required_composition_tests::required_composition_dynamic_is_absorbing_after_unknown_check` — pass
- `types::evidence::required_composition_tests::required_composition_is_established_only_from_established_inputs` — pass
- `types::evidence::required_composition_tests::required_composition_preserves_component_provenance` — pass
- `types::evidence::required_composition_tests::flow_join_provenance_is_idempotent_across_repeated_fixpoint_joins` — pass
- `types::evidence::required_composition_tests::required_composition_unknown_is_absorbing` — pass
- `types::evidence::required_composition_tests::required_composition_weakens_when_any_input_is_assumed` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass

### semantic-72f7307cefbaa030

- `semantic::capabilities::authority::established_body_certifies_declared_public_return_without_narrowing_api` — pass
- `semantic::capabilities::authority::assumed_body_yields_satisfied_assumed_validation` — pass
- `semantic::capabilities::authority::exact_dispatch_does_not_upgrade_assumed_source_return` — pass
- `semantic::capabilities::authority::invalid_tail_recovery_knowledge_is_not_published_as_proven_return` — pass
- `semantic::capabilities::authority::vacuous_never_body_yields_satisfied_established_validation` — pass
- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — pass
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — pass
- `semantic::capabilities::authority::missing_initializer_stays_ineligible_instead_of_laundering_annotation` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — pass
- `semantic::foundations::advisory_domain::advisory_fact_keeps_confidence_and_bounded_canonical_provenance` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::foundations::binding_contracts::eligible_no_evidence_receives_assumption_but_coverage_gap_does_not` — pass
- `semantic::foundations::binding_contracts::established_actual_is_retained_and_validated_against_contract` — pass
- `semantic::foundations::binding_contracts::no_contract_keeps_current_fact_unconstrained` — pass
- `semantic::foundations::binding_contracts::refuted_contract_does_not_replace_actual_knowledge` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::foundations::expression_composition::assumed_list_element_weakens_aggregate` — pass
- `semantic::foundations::expression_composition::dynamic_element_sequence_literal_publishes_any_without_erasure` — pass
- `semantic::foundations::expression_composition::invalid_known_dependency_remains_analyzable_with_causal_state` — pass
- `semantic::foundations::expression_composition::map_unknown_key_and_value_do_not_disappear` — pass
- `semantic::foundations::expression_composition::tuple_and_record_members_preserve_unknown_and_assumed_state` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::foundations::generic_inference_proof_integrity::dynamic_non_return_generic_premise_keeps_fixed_return_known` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::foundations::knowledge::flow_join_is_fail_closed_and_preserves_epistemic_status` — pass
- `semantic::foundations::knowledge::formal_knowledge_exposes_status_and_origin_without_changing_type_identity` — pass
- `semantic::foundations::knowledge::normal_return_summary_preserves_assumed_exit_evidence` — pass
- `semantic::foundations::knowledge::type_transformation_preserves_epistemic_status_origin_and_provenance` — pass
- `semantic::foundations::semantic_correctness_regressions::knowledge_join_unknown_reason_is_order_independent` — pass
- `semantic::incremental::fingerprints::callable_body_product_distinguishes_unknown_and_dynamic_flow` — pass
- `semantic::incremental::fingerprints::callable_body_product_ignores_source_ranges_and_type_provenance` — pass
- `semantic::incremental::fingerprints::declaration_surface_product_ignores_type_evidence_provenance_but_input_tracks_it` — pass
- `semantic::foundations::generic_inference_proof_integrity::generic_known_argument_still_publishes_established_result` — pass

The selected witnesses establish the documented evidence and consumer
boundaries, not exhaustive verification of all inference, flow,
artifact admission or executable lowering paths. No behavioral code was
modified in this documentation tranche.

## DOC-SEM-06 — relation outcomes and authority qualification

Source baseline: `50f88bba8` plus the local worktree, 2026-12-15.
The tranche adds architecture Markdown and documentation comments in
four implementation files, verified against immediate pre-edit source.
One integration fixture was corrected; no production behavior changed.

| Gate | Result |
|---|---|
| Debug build | Pass; 1m 04s, both test executables rebuilt |
| Library selection | 35 passed, 0 failed; 0.13s |
| Initial integration selection | 17 passed, 1 failed; 17.57s |
| Corrected fixture rebuild and focused execution | Pass; 22.08s build, 0.01s test |
| Final integration selection | 18 passed, 0 failed; 16.89s |
| Strict private-item Rustdoc | Pass; 1m 21s including build lock wait |
| Relative links, whitespace, targeted diff check | Pass |

The failed fixture was
`generic_supertype_specialization_materializes_in_live_store`.
It created a standalone MapTypeHierarchy without Int-to-Object inheritance,
but expected Names<Int> to be a subtype of Sequence<Object>. Any is
the semantic top; Object is nominal. The fixture now installs the explicit
Int-to-Object edge and retains the original specialization/materialization
assertions. The isolated recheck and complete 18-test rerun passed.

The final selection uses the Cargo-reported library executable and the
rebuilt integration executable. Both use `RUST_MIN_STACK=33554432`
and `--exact --test-threads=2` for the complete selected executions.
No release build, staging or commit was performed.

### telos_semantic-ad03c5ef84de9c59

- `generic_evidence::refinement_tests::lexical_subtype_assumption_is_directional_and_respects_equivalence` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_cancellation_and_budget_exhaustion` — pass
- `types::outcome::budget_activity_tests::each_query_budget_charge_and_scc_reset_advances_activity` — pass
- `types::outcome::budget_activity_tests::saturated_activity_never_proves_a_scope_pure` — pass
- `types::outcome::scc_round_tests::a_new_scc_round_restores_the_iteration_allowance` — pass
- `generic_evidence::refinement_tests::branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass
- `types::store::tests::declaration_binder_variance_changes_advance_relation_authority` — pass

### semantic-72f7307cefbaa030

- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass


The six initial architecture mechanisms now have focused qualification
receipts. This does not qualify all compiler behavior. In particular,
REL-GAP-01 through REL-GAP-05 in the relation specification remain open
enforcement investigations. The existing cache replay witness tests
generic extra-data replay, not exact fingerprint replay across every
checker child scope. No behavioral cache hardening is claimed.

## REL-GAP-01 — measured recursive relation depth

Source baseline: `50f88bba8` plus the working tree, 2026-12-15.
This is a behavioral correction, separate from the initial DOC-SEM-06
receipt. The prior open-gap inventory is historical.

The before-fix witness failed: the sixteen-element width-one relation
stored depth 17 instead of 1. The corrected traversal records maximum
entered depth independently of retained memo entries, including fast
paths, hits and discarded blocked branches. A traversal memo hit checks
the active depth limit without expanding a pair; cold-miss step/pair
charging precedence remains unchanged. No variance, hierarchy, assumption
or observation policy was changed in this slice.

| Gate | Result |
|---|---|
| Before-fix focused test | Expected failure: depth 17 vs 1; debug build 48.71s |
| After-fix relation module | 35 passed, 0 failed; execution 0.13s |
| After-fix debug build | Pass; 1m 32s including shared Cargo lock wait |
| Integration selection | 18 passed, 0 failed; 17.52s; debug build 1m 08s including lock wait |
| Strict private-item Rustdoc | Pass; 1m 16s including lock wait; no warnings |

The three added witnesses are included in the full module selection below.
Reproduction: `CARGO_INCREMENTAL=0 cargo test -p telos-semantic --lib types::relation::tests -- --test-threads=2`.
Configured sccache and Rust flags were retained; no release build.

### Executed relation unit tests

- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass

The depth contract is the maximum actual recursive entry reached, not
an expanded proof-tree height or equal warm/cold pair/step charges.
REL-GAP-02 through REL-GAP-05 remain open.

### Executed integration witnesses

- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass

53/53 selected post-fix executions passed. The original failure remains recorded above.

## REL-GAP-02 — explicit relation cache authority generations

Baseline `50f88bba8` plus the local worktree, 2026-12-15.
Production changes are confined to `checker/context.rs` and
`types/relation.rs`; existing concurrent changes are preserved.

The checker now assigns nonreused process-local hierarchy generations
at wrapper construction, clone and attachment mutation. Bare and contextual
relations use distinct assumption tokens; a hash hit must also match the
exact effective constraint sequence. Only the most recent contextual
sequence is retained per hierarchy. Changes abandon prior contextual keys,
which remain bounded by the original FIFO cache capacity. No global cache
or portable token is introduced. The public key field `assumptions_hash`
is renamed `assumptions_token`; in-tree call sites and tests are migrated.
The low-level cache still trusts caller-supplied authority.

| Gate | Result |
|---|---|
| Debug library compilation | Pass; 58.11s |
| Focused generation witness | Pass |
| Checker context and relation unit selection | 57 passed, 0 failed, 1 existing ignored benchmark; 1.16s |
| Integration selection | 30 passed, 0 failed; 20.07s; debug rebuild 57.84s including lock wait |
| Strict private-item Rustdoc | Pass; 37.17s including lock wait; no warnings |

The focused tests establish shared-control isolation across sequential
contexts with differing hierarchy facts, fresh child/probe generations,
clone separation, signature and observation-DB attachment renewal,
unchanged-context cache hits, forced hash-collision separation, and
changed contextual proof outcomes. Conformance attachment renewal is
source-inspected, not independently exercised as a changed proof fixture.
No pre-fix stale-result execution is claimed; the previous pointer/hash
risk was identified by source inspection. Exact dependency observation
replay remains REL-GAP-03. Cache hit rate and elapsed-time performance
were not benchmarked. No release build or commit was performed.

### Executed unit witnesses

- `checker::context::tests::expression_owner_stack_unwinds_in_all_build_profiles` — pass
- `checker::context::tests::dispatch_target_preserves_callable_identity` — pass
- `checker::context::tests::flow_invariant_is_recorded_before_callable_containment` — pass
- `checker::context::tests::late_blocked_relation_revokes_committed_tuple_construction` — pass
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes` — pass
- `checker::context::tests::native_availability_receipts_are_module_and_static_definition_scoped` — pass
- `checker::context::tests::present_internal_surface_route_does_not_require_callable_signature` — pass
- `checker::context::tests::published_annotation_diagnostics_join_all_error_causes` — pass
- `checker::context::tests::relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority` — pass
- `checker::context::tests::relation_authority_generations_isolate_shared_control_contexts_and_attachments` — pass
- `checker::context::tests::native_signature_cache_restores_binders_and_isolates_incomplete_authority` — pass
- `checker::context::tests::synthesize_method_call_emits_hint_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_method_call_resolves_exact_module_function_route` — pass
- `checker::context::tests::synthesize_set_property_rejects_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_setter_routes_and_selective_setter_only_import` — pass
- `checker::context::tests::synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity` — pass
- `checker::context::tests::tracking_resolver_demands_only_a_known_deferred_static_definition` — pass
- `checker::context::tests::tracking_resolver_demands_the_exact_unready_type_member_owner` — pass
- `checker::context::tests::tracking_resolver_records_exact_missing_public_route_dependency` — pass
- `checker::context::tests::tracking_resolver_records_imported_capability_and_route_dependencies` — pass
- `checker::context::tests::unsupported_call_publishes_bottom_intrinsic_and_stops_flow` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `checker::context::tests::scoped_native_dispatch_rebuilds_for_distinct_store_forks` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass

Ignored existing benchmark: `checker::context::tests::scoped_native_dispatch_debug_scale`.

### Executed integration witnesses

- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — pass
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass

87 selected executions passed; one pre-existing benchmark was ignored.
The first integration build failed on E0283 in concurrent tuple-expansion
work in checker/expression.rs. The concurrent implementer added the missing
type annotation; the retry built and passed. This slice did not edit that file.
REL-GAP-03 through REL-GAP-05 remain open.

## REL-GAP-03 — exact scoped relation dependency evidence

Baseline `50f88bba8` plus the local worktree, 2026-12-15.
Production changes are confined to `checker/context.rs`, `checker/body.rs`
and `types/relation.rs`. Both checker cached subtype paths now capture
subjects and exact observations in one invocation-local scope. Exact
fingerprints are replayed without lookup; the normalized incoming batch
is checked before merging. A conflict retains the earlier evidence,
retires the rejected cache entry, and marks the attempt nonpublishable.
Child resolver scopes share conflict state; isolated flow probes propagate
detected conflicts, not their discarded observation collections.

The body observation snapshot was also moved after finalization, including
return-contract checking and deferred trait-surface reads. This closes a
separate capture-order defect. The existing remaining-budget and terminal
sidecar sampling order is not redesigned in this slice.

| Gate | Result |
|---|---|
| Debug library compilation | Pass; 1m 09s |
| Initial checker-context selection | 26 passed, 0 failed, 1 existing ignored benchmark; 1.14s |
| Expanded context/relation/publication unit selection | 68 passed, 0 failed, 1 existing ignored benchmark; 1.82s |
| Main integration selection | 41 passed, 0 failed; 30.05s; debug rebuild 1m 16s including lock wait |
| Additional attribute-phase selection | 2 passed, 1 failed; 3.51s |
| Strict private-item Rustdoc | Pass; 1m 29s including lock wait; no warnings |

Four new witnesses exercise exact cache payload isolation, recovery of
captured fingerprints after clearing collectors, retention of uncaptured
subjects, both cached subtype paths, cold conflicting reads after changing
attached database authority, a synthetic cached replay conflict, atomic
batch rejection and finalization-only return-contract reads. The conflict
witness also verifies that finalization cannot produce a Ready candidate
or established return contract. Existing publication witnesses validate
rejection of stale observations and retained-state preservation. No
full pre-fix executable reproduction is claimed for these new tests.

Scope: this is the actual tracked-read/cache transport contract, not
exhaustive provider observation coverage. The non-relation first-capture
helpers, missing/deferred root acquisition, nested existential proof-table
reads and publication scheduling remain separate investigations. Normal
body providers attach one immutable DB borrow per attempt; arbitrary
interleaving/repeated attachment of inconsistent external read authority
is not certified. The merge scope is restored on normal return, not a
general panic-recovery protocol. No performance benchmark or release
build was performed.

### Executed unit witnesses

- `checker::context::tests::expression_owner_stack_unwinds_in_all_build_profiles` — pass
- `checker::context::tests::dispatch_target_preserves_callable_identity` — pass
- `checker::context::tests::finalized_body_observations_include_return_contract_relation_reads` — pass
- `checker::context::tests::late_blocked_relation_revokes_committed_tuple_construction` — pass
- `checker::context::tests::flow_invariant_is_recorded_before_callable_containment` — pass
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes` — pass
- `checker::context::tests::native_availability_receipts_are_module_and_static_definition_scoped` — pass
- `checker::context::tests::present_internal_surface_route_does_not_require_callable_signature` — pass
- `checker::context::tests::published_annotation_diagnostics_join_all_error_causes` — pass
- `checker::context::tests::relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority` — pass
- `checker::context::tests::relation_authority_generations_isolate_shared_control_contexts_and_attachments` — pass
- `checker::context::tests::relation_cache_replays_exact_observations_and_leaves_uncaptured_subjects_uncaptured` — pass
- `checker::context::tests::relation_observation_conflict_rejects_cold_and_cached_evidence_without_overwriting` — pass
- `checker::context::tests::relation_observation_merge_is_atomic_on_conflicting_batch` — pass
- `checker::context::tests::native_signature_cache_restores_binders_and_isolates_incomplete_authority` — pass
- `checker::context::tests::synthesize_method_call_emits_hint_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_method_call_resolves_exact_module_function_route` — pass
- `checker::context::tests::synthesize_set_property_rejects_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_setter_routes_and_selective_setter_only_import` — pass
- `checker::context::tests::synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity` — pass
- `checker::context::tests::tracking_resolver_demands_only_a_known_deferred_static_definition` — pass
- `checker::context::tests::tracking_resolver_demands_the_exact_unready_type_member_owner` — pass
- `checker::context::tests::tracking_resolver_records_exact_missing_public_route_dependency` — pass
- `checker::context::tests::tracking_resolver_records_imported_capability_and_route_dependencies` — pass
- `checker::context::tests::unsupported_call_publishes_bottom_intrinsic_and_stops_flow` — pass
- `db::transaction_tests::detached_observation_validation_distinguishes_current_stale_and_unavailable_authority` — pass
- `db::transaction_tests::observed_blocked_state_retains_wakeup_dependencies` — pass
- `db::transaction_tests::observed_publication_rejection_preserves_retained_state_and_edges` — pass
- `db::transaction_tests::recorded_publication_preserves_validation_and_error_precedence` — pass
- `db::transaction_tests::rollback_restores_query_products_dependencies_indexes_revision_and_scheduler` — pass
- `db::transaction_tests::same_revision_changes_revoke_transitive_validation_without_eviction` — pass
- `db::transaction_tests::typed_absence_is_not_missing_or_fingerprint_only_authority` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `checker::context::tests::scoped_native_dispatch_rebuilds_for_distinct_store_forks` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass

Ignored existing benchmark: `checker::context::tests::scoped_native_dispatch_debug_scale`.

### Executed integration witnesses

- `semantic::capabilities::authority::assumed_body_yields_satisfied_assumed_validation` — pass
- `semantic::capabilities::authority::established_body_certifies_declared_public_return_without_narrowing_api` — pass
- `semantic::capabilities::authority::invalid_tail_recovery_knowledge_is_not_published_as_proven_return` — pass
- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — pass
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — pass
- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::legacy_universe_core_path_is_not_a_dependency_sentinel` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head` — pass
- `semantic::incremental::db::base::callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing` — pass
- `semantic::incremental::db::base::reverse_invalidation_reaches_full_dependency_closure_deterministically` — pass
- `semantic::incremental::db::incremental::record_dependency_rejects_ready_but_unvalidated_dependency` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers` — pass
- `semantic::incremental::type_store_revisions::cancelled_update_preserves_last_known_good` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass
- `semantic::incremental::type_store_revisions::publication_effects_distinguish_initial_graph_build_from_body_edit` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass
- `semantic::integration::phase_evidence::attribute_argument_roots_emit_exact_prelude_and_import_reads` — pass
- `semantic::integration::phase_evidence::attribute_argument_dynamic_trait_send_falls_back_to_runtime_imports` — pass

### Open attribute-phase witness

`semantic::integration::phase_evidence::attribute_argument_selected_callable_emits_external_owner_requirement`
failed the expected Complete import-coverage assertion (actual Incomplete).
An isolated diagnostic rerun reproduced the failure and revealed an empty
snapshot attribute-analysis map and no consumer module diagnostics. The
assertion-only diagnostic instrumentation was removed and the test file's
tracked diff is empty. The session omits blocked attribute query products;
the exact prerequisite causing the absence was not established. Attribute
argument checking attaches no observation DB and its provider currently
discards the captured observation sidecar in favor of its existing
ensure-current policy. This is a separate read/publication path requiring
investigation; neither an introduced regression nor a pre-existing current
failure was proved by an exact pre/post comparison. The older December 13
full-suite receipt failed this witness with a different poisoned-lock error
and is not a valid baseline for the present coverage failure.

The main selected scope passed 109/109 (68 unit and 41 integration),
with an additional two passing attribute witnesses, one failing attribute
witness and one existing ignored benchmark. Strict Rustdoc passed. Do not
interpret this as an all-green expanded qualification or full-suite pass.
REL-GAP-04 and REL-GAP-05 remain open, along with the broader attribute
provider and exact read-coverage investigations.

## REL-GAP-04 — direct relation/proof resource control and finalization

Baseline `50f88bba8` plus the local worktree, 2026-12-15.
Production changes: `types/relation.rs`, `generic_evidence.rs`,
`checker/context.rs`, `checker/existential_coercion.rs`, and
`checker/body.rs`. The direct existential relation/proof bridge inherits
and returns the full caller budget, shares cancellation authority and
carries entered depth into the outer relation memo. Nested subtype
obligations entered through this bridge do not reset its pair counter.
Generic proof candidate classification preserves encountered operational
terminals before success/coherence selection; operational failures are
not retained as completed proof memo entries. Checker lexical fallback
and coercion reproof use caller control. Finalization returns observation,
owner-demand, remaining-budget and operational-terminal sidecars after
its checking reads and final status promotion.

| Gate | Result |
|---|---|
| Initial debug compilation | Pass; 1m 05s |
| Debug compilation with three new witnesses | Pass; 2m 55s including Cargo lock wait |
| Context/relation/generic evidence unit selection | 80 passed, 0 failed, 1 existing ignored benchmark; 1.16s |
| Integration selection | 67 passed, 0 failed; 46.80s; debug build 2m 42s including lock wait |
| Strict private-item Rustdoc | Pass; 2m 50s including lock wait; no warnings |

The three new witnesses exercise an existential proof using the caller's
last step, nested subtype pair exhaustion without reset, cache depth
admission with the nested proof entry, cancellation, and finalization-time
budget exhaustion with the exact report and consumed counter. No pre-fix
executable reproduction is claimed. Operational memo admission and
candidate failure precedence were source-inspected and exercised by the
broader selection, not isolated in a competing-candidate fixture.

This is a direct bridge correction, not universal cross-engine control.
Three derived-rule proof contexts in `types/projection.rs` still create
default control. Other convenience APIs and proof-table observation
coverage need separate audits. The new absolute entry-depth scope covers
the direct relation/proof bridge, not all normalization/structural
reflection call stacks. No performance claim or release build. The
REL-GAP-03 attribute-phase import-coverage failure remains unresolved.

### Executed unit witnesses

- `checker::context::tests::expression_owner_stack_unwinds_in_all_build_profiles` — pass
- `checker::context::tests::dispatch_target_preserves_callable_identity` — pass
- `checker::context::tests::finalization_resource_sidecar_reports_actual_return_check_terminal` — pass
- `checker::context::tests::finalized_body_observations_include_return_contract_relation_reads` — pass
- `checker::context::tests::flow_invariant_is_recorded_before_callable_containment` — pass
- `checker::context::tests::late_blocked_relation_revokes_committed_tuple_construction` — pass
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes` — pass
- `checker::context::tests::native_availability_receipts_are_module_and_static_definition_scoped` — pass
- `checker::context::tests::present_internal_surface_route_does_not_require_callable_signature` — pass
- `checker::context::tests::published_annotation_diagnostics_join_all_error_causes` — pass
- `checker::context::tests::relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority` — pass
- `checker::context::tests::relation_authority_generations_isolate_shared_control_contexts_and_attachments` — pass
- `checker::context::tests::relation_cache_replays_exact_observations_and_leaves_uncaptured_subjects_uncaptured` — pass
- `checker::context::tests::relation_observation_conflict_rejects_cold_and_cached_evidence_without_overwriting` — pass
- `checker::context::tests::relation_observation_merge_is_atomic_on_conflicting_batch` — pass
- `checker::context::tests::native_signature_cache_restores_binders_and_isolates_incomplete_authority` — pass
- `checker::context::tests::synthesize_method_call_emits_hint_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_method_call_resolves_exact_module_function_route` — pass
- `checker::context::tests::synthesize_set_property_rejects_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_setter_routes_and_selective_setter_only_import` — pass
- `checker::context::tests::synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity` — pass
- `checker::context::tests::tracking_resolver_demands_only_a_known_deferred_static_definition` — pass
- `checker::context::tests::tracking_resolver_demands_the_exact_unready_type_member_owner` — pass
- `checker::context::tests::tracking_resolver_records_exact_missing_public_route_dependency` — pass
- `checker::context::tests::tracking_resolver_records_imported_capability_and_route_dependencies` — pass
- `checker::context::tests::unsupported_call_publishes_bottom_intrinsic_and_stops_flow` — pass
- `generic_evidence::refinement_tests::assumed_trait_default_self_matches_its_canonical_store_form_only` — pass
- `generic_evidence::refinement_tests::branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_minimize_branch_edges_before_path_length` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_prefer_lexical_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_reject_missing_and_negative_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_one_fact_and_ignore_unrelated_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_two_fact_path_deterministically` — pass
- `generic_evidence::refinement_tests::evidence_layout_follows_constraint_sequence_across_type_store_relocation` — pass
- `generic_evidence::refinement_tests::lexical_equality_is_congruent_through_applied_type_arguments` — pass
- `generic_evidence::refinement_tests::lexical_subtype_assumption_is_directional_and_respects_equivalence` — pass
- `generic_evidence::refinement_tests::nested_proof_subtype_obligation_cannot_reset_enclosing_pair_budget` — pass
- `generic_evidence::refinement_tests::refine_type_is_independent_of_equality_direction_and_order` — pass
- `generic_evidence::refinement_tests::refine_type_keeps_parameter_cycles_symbolic_and_owner_facts_isolated` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_cancellation_and_budget_exhaustion` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_unresolved_projection_outcome` — pass
- `generic_evidence::refinement_tests::refine_type_reports_recursive_component_without_inventing_a_type` — pass
- `generic_evidence::refinement_tests::refine_type_transitive_projection_matches_parameter_under_assumed_conformance` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::existential_pack_charges_caller_and_preserves_depth_on_cache_hits` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `checker::context::tests::scoped_native_dispatch_rebuilds_for_distinct_store_forks` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass

Ignored existing benchmark: `checker::context::tests::scoped_native_dispatch_debug_scale`.

### Executed integration witnesses

- `semantic::capabilities::authority::assumed_body_yields_satisfied_assumed_validation` — pass
- `semantic::capabilities::authority::established_body_certifies_declared_public_return_without_narrowing_api` — pass
- `semantic::capabilities::authority::invalid_tail_recovery_knowledge_is_not_published_as_proven_return` — pass
- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — pass
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — pass
- `semantic::capabilities::existential::any_trait_alias_forms_an_existential_type` — pass
- `semantic::capabilities::existential::associated_type_binding_in_existential_is_diagnosed` — pass
- `semantic::capabilities::existential::child_existential_widens_to_parent_existential` — pass
- `semantic::capabilities::existential::dispatchability_accepts_instance_only_traits_and_names_each_rejection` — pass
- `semantic::capabilities::existential::conforming_class_packs_into_existential_of_its_trait_and_supertrait` — pass
- `semantic::capabilities::existential::existential_identity_is_exact_trait_reference` — pass
- `semantic::capabilities::existential::existential_does_not_expose_members_of_unrelated_traits` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_trait_members` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_where_surfaces_are_visible` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_callable_and_field_signatures` — pass
- `semantic::capabilities::existential::generic_parameter_bounded_by_trait_packs_in_every_assignability_position` — pass
- `semantic::capabilities::existential::identical_existential_flow_records_no_coercion` — pass
- `semantic::capabilities::existential::multi_application_parent_is_ambiguous_through_an_existential` — pass
- `semantic::capabilities::existential::generic_pack_refreshes_when_generic_bound_changes` — pass
- `semantic::capabilities::existential::non_conforming_class_does_not_pack` — pass
- `semantic::capabilities::existential::pack_and_upcast_sites_are_recorded_in_every_assignability_position` — pass
- `semantic::capabilities::existential::parent_existential_does_not_narrow_to_child_existential` — pass
- `semantic::capabilities::existential::self_in_result_position_erases_to_the_existential` — pass
- `semantic::capabilities::existential::send_through_existential_selects_own_and_inherited_requirements` — pass
- `semantic::capabilities::existential::pack_dependency_refreshes_when_the_conformance_changes` — pass
- `semantic::capabilities::existential::type_test_against_existential_is_static_when_decided_and_diagnosed_otherwise` — pass
- `semantic::capabilities::existential::unconstrained_generic_parameter_records_no_pack_coercion` — pass
- `semantic::capabilities::existential::signature_formation_diagnostic_follows_edits_to_the_named_trait` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::existential::union_pack_records_one_coercion_and_follows_each_member_conformance` — pass
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::legacy_universe_core_path_is_not_a_dependency_sentinel` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head` — pass
- `semantic::incremental::db::base::callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing` — pass
- `semantic::incremental::db::base::reverse_invalidation_reaches_full_dependency_closure_deterministically` — pass
- `semantic::incremental::db::incremental::record_dependency_rejects_ready_but_unvalidated_dependency` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers` — pass
- `semantic::incremental::type_store_revisions::cancelled_update_preserves_last_known_good` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass
- `semantic::incremental::type_store_revisions::publication_effects_distinguish_initial_graph_build_from_body_edit` — pass
- `semantic::integration::phase_evidence::attribute_argument_roots_emit_exact_prelude_and_import_reads` — pass
- `semantic::integration::phase_evidence::attribute_argument_dynamic_trait_send_falls_back_to_runtime_imports` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass

147 selected executions passed (80 unit, 67 integration); one existing
benchmark was ignored. The known attribute-phase failure from REL-GAP-03
was not rerun and remains open. The direct bridge/finalization slice is
qualified; broader REL-GAP-04 projection control is not closed.

## REL-GAP-04 — projection guard resource control

Baseline `50f88bba8` plus the local worktree, 2026-12-15.
Production changes: `types/projection.rs` and `generic_evidence.rs`.
All three derived projection guard sites use caller budget and cancellation,
copy updated resource state back, and return operational terminals without
collapsing them to an unsuccessful candidate. Absolute proof/normalization
entry depth and inherited relation-pair ownership are independent. The two
explicit proof-to-normalization paths propagate depth and return peak depth.
Obligation identity/lexical shortcuts respect cancellation and entry depth.

| Gate | Result |
|---|---|
| Debug library/integration build | Pass; 1m 41s including lock wait |
| Final debug library rebuild | Pass; 40.25s including lock wait; new witness present |
| Context/relation/generic evidence unit selection | 81 passed, 0 failed, 1 existing ignored benchmark; 1.11s |
| Expanded integration selection | 123 passed, 0 failed; 81.57s |
| Strict private-item Rustdoc | Pass; 49.38s including lock wait, no warnings |
| Separate previously failing attribute witness | Reproduced: Incomplete vs Complete import coverage |
| Architecture links, whitespace and targeted diff check | Pass |

New witnesses: `proof_obligation_identity_shortcuts_respect_inherited_depth_and_cancellation`
and `derived_projection_guards_share_budget_and_absolute_depth`. The integration
fixture exercises exact and generic normalization of a guarded two-stage derived
conformance chain. A step allowance of 3 fails at step 4, depth allowance 1 fails
at entry depth 2, ordinary normalization succeeds and cancellation is preserved.
The generic exact fallback is routed through the same helper but was not isolated
as a separate executed branch fixture. No pre-fix executable reproduction,
full-suite or performance claim. Debug only; configured sccache and Rust flags
retained. No staging, commit or release build.

Exact witness resolution in `impls.rs` still uses independent default control for
associated binding and trait-header normalization; its recursive supertrait
resolution, value-binding fits, other proof convenience callers and observation
coverage remain open. The separately rerun attribute-phase witness still fails;
its causal prerequisite and relationship to REL-GAP-03 remain unresolved.

### Executed unit witnesses

- `checker::context::tests::expression_owner_stack_unwinds_in_all_build_profiles` — pass
- `checker::context::tests::dispatch_target_preserves_callable_identity` — pass
- `checker::context::tests::finalization_resource_sidecar_reports_actual_return_check_terminal` — pass
- `checker::context::tests::finalized_body_observations_include_return_contract_relation_reads` — pass
- `checker::context::tests::flow_invariant_is_recorded_before_callable_containment` — pass
- `checker::context::tests::late_blocked_relation_revokes_committed_tuple_construction` — pass
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes` — pass
- `checker::context::tests::native_availability_receipts_are_module_and_static_definition_scoped` — pass
- `checker::context::tests::present_internal_surface_route_does_not_require_callable_signature` — pass
- `checker::context::tests::published_annotation_diagnostics_join_all_error_causes` — pass
- `checker::context::tests::relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority` — pass
- `checker::context::tests::relation_authority_generations_isolate_shared_control_contexts_and_attachments` — pass
- `checker::context::tests::relation_cache_replays_exact_observations_and_leaves_uncaptured_subjects_uncaptured` — pass
- `checker::context::tests::relation_observation_conflict_rejects_cold_and_cached_evidence_without_overwriting` — pass
- `checker::context::tests::relation_observation_merge_is_atomic_on_conflicting_batch` — pass
- `checker::context::tests::native_signature_cache_restores_binders_and_isolates_incomplete_authority` — pass
- `checker::context::tests::synthesize_method_call_emits_hint_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_method_call_resolves_exact_module_function_route` — pass
- `checker::context::tests::synthesize_set_property_rejects_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_setter_routes_and_selective_setter_only_import` — pass
- `checker::context::tests::synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity` — pass
- `checker::context::tests::tracking_resolver_demands_only_a_known_deferred_static_definition` — pass
- `checker::context::tests::tracking_resolver_demands_the_exact_unready_type_member_owner` — pass
- `checker::context::tests::tracking_resolver_records_exact_missing_public_route_dependency` — pass
- `checker::context::tests::tracking_resolver_records_imported_capability_and_route_dependencies` — pass
- `checker::context::tests::unsupported_call_publishes_bottom_intrinsic_and_stops_flow` — pass
- `generic_evidence::refinement_tests::assumed_trait_default_self_matches_its_canonical_store_form_only` — pass
- `generic_evidence::refinement_tests::branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_minimize_branch_edges_before_path_length` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_prefer_lexical_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_reject_missing_and_negative_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_one_fact_and_ignore_unrelated_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_two_fact_path_deterministically` — pass
- `generic_evidence::refinement_tests::evidence_layout_follows_constraint_sequence_across_type_store_relocation` — pass
- `generic_evidence::refinement_tests::lexical_equality_is_congruent_through_applied_type_arguments` — pass
- `generic_evidence::refinement_tests::lexical_subtype_assumption_is_directional_and_respects_equivalence` — pass
- `generic_evidence::refinement_tests::nested_proof_subtype_obligation_cannot_reset_enclosing_pair_budget` — pass
- `generic_evidence::refinement_tests::proof_obligation_identity_shortcuts_respect_inherited_depth_and_cancellation` — pass
- `generic_evidence::refinement_tests::refine_type_is_independent_of_equality_direction_and_order` — pass
- `generic_evidence::refinement_tests::refine_type_keeps_parameter_cycles_symbolic_and_owner_facts_isolated` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_cancellation_and_budget_exhaustion` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_unresolved_projection_outcome` — pass
- `generic_evidence::refinement_tests::refine_type_reports_recursive_component_without_inventing_a_type` — pass
- `generic_evidence::refinement_tests::refine_type_transitive_projection_matches_parameter_under_assumed_conformance` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `checker::context::tests::scoped_native_dispatch_rebuilds_for_distinct_store_forks` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::existential_pack_charges_caller_and_preserves_depth_on_cache_hits` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass

Ignored existing benchmark: `checker::context::tests::scoped_native_dispatch_debug_scale`.

### Executed integration witnesses

- `semantic::capabilities::authority::assumed_body_yields_satisfied_assumed_validation` — pass
- `semantic::capabilities::authority::established_body_certifies_declared_public_return_without_narrowing_api` — pass
- `semantic::capabilities::authority::invalid_tail_recovery_knowledge_is_not_published_as_proven_return` — pass
- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — pass
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — pass
- `semantic::capabilities::derived_conformance::assumed_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_conformance` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_equality` — pass
- `semantic::capabilities::derived_conformance::budget_and_cancellation_preserved_in_rule_proof` — pass
- `semantic::capabilities::derived_conformance::conditional_iterator_feeds_derived_iterable` — pass
- `semantic::capabilities::derived_conformance::derived_associated_item_normalizes_through_antecedent_evidence` — pass
- `semantic::capabilities::derived_conformance::derived_associated_iterator_is_exact_subject` — pass
- `semantic::capabilities::derived_conformance::derived_equality_solver_consumes_rule_binding` — pass
- `semantic::capabilities::derived_conformance::derived_iterator_rule_satisfies_iterable_contract_using_memoized_iterator_proof` — pass
- `semantic::capabilities::derived_conformance::derived_projection_guards_share_budget_and_absolute_depth` — pass
- `semantic::capabilities::derived_conformance::derived_projection_normalizes_inside_nested_type` — pass
- `semantic::capabilities::derived_conformance::derived_rule_failed_has_no_partial_evidence` — pass
- `semantic::capabilities::derived_conformance::dynamic_does_not_satisfy_trait_contract` — pass
- `semantic::capabilities::derived_conformance::exact_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::exact_trait_header_proof_publishes_associated_normalized_target_and_trait_arguments` — pass
- `semantic::capabilities::derived_conformance::explicit_and_derived_exact_relation_conflict` — pass
- `semantic::capabilities::derived_conformance::explicit_trait_contract_validates_successfully` — pass
- `semantic::capabilities::derived_conformance::generic_derived_associated_projection_remains_symbolic` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_associated_binding_uses_trait_owned_requirement` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_constraint_order_is_fingerprint_stable` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_order_does_not_select_winner` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_parameter_renaming_is_semantically_equal` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_witness_does_not_enter_inherent_surface` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_requires_consequent_trait_ownership` — pass
- `semantic::capabilities::derived_conformance::guarded_generic_target_conformance_forms_rule` — pass
- `semantic::capabilities::derived_conformance::mutual_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::nested_derived_chain_works` — pass
- `semantic::capabilities::derived_conformance::non_iterator_does_not_derive_iterable` — pass
- `semantic::capabilities::derived_conformance::overlapping_generic_target_rules_are_rejected` — pass
- `semantic::capabilities::derived_conformance::self_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::trait_contract_does_not_require_associated_declaration_bound_syntax` — pass
- `semantic::capabilities::derived_conformance::trait_contract_constraint_order_is_canonical` — pass
- `semantic::capabilities::derived_conformance::trait_contract_qualified_nested_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_recursive_implication_terminates_without_success` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_associated_item_mismatch` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_nonconforming_associated_iterator` — pass
- `semantic::capabilities::derived_conformance::trait_contract_unknown_own_associated_projection_diagnoses` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_associated_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_forms` — pass
- `semantic::capabilities::derived_conformance::unguarded_generic_target_conformance_is_rejected` — pass
- `semantic::capabilities::existential::any_trait_alias_forms_an_existential_type` — pass
- `semantic::capabilities::existential::associated_type_binding_in_existential_is_diagnosed` — pass
- `semantic::capabilities::existential::child_existential_widens_to_parent_existential` — pass
- `semantic::capabilities::existential::conforming_class_packs_into_existential_of_its_trait_and_supertrait` — pass
- `semantic::capabilities::existential::dispatchability_accepts_instance_only_traits_and_names_each_rejection` — pass
- `semantic::capabilities::existential::existential_does_not_expose_members_of_unrelated_traits` — pass
- `semantic::capabilities::existential::existential_identity_is_exact_trait_reference` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_trait_members` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_where_surfaces_are_visible` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_callable_and_field_signatures` — pass
- `semantic::capabilities::existential::generic_parameter_bounded_by_trait_packs_in_every_assignability_position` — pass
- `semantic::capabilities::existential::identical_existential_flow_records_no_coercion` — pass
- `semantic::capabilities::existential::multi_application_parent_is_ambiguous_through_an_existential` — pass
- `semantic::capabilities::existential::non_conforming_class_does_not_pack` — pass
- `semantic::capabilities::existential::generic_pack_refreshes_when_generic_bound_changes` — pass
- `semantic::capabilities::existential::pack_and_upcast_sites_are_recorded_in_every_assignability_position` — pass
- `semantic::capabilities::existential::parent_existential_does_not_narrow_to_child_existential` — pass
- `semantic::capabilities::existential::self_in_result_position_erases_to_the_existential` — pass
- `semantic::capabilities::existential::send_through_existential_selects_own_and_inherited_requirements` — pass
- `semantic::capabilities::existential::pack_dependency_refreshes_when_the_conformance_changes` — pass
- `semantic::capabilities::existential::type_test_against_existential_is_static_when_decided_and_diagnosed_otherwise` — pass
- `semantic::capabilities::existential::unconstrained_generic_parameter_records_no_pack_coercion` — pass
- `semantic::capabilities::existential::signature_formation_diagnostic_follows_edits_to_the_named_trait` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::existential::union_pack_records_one_coercion_and_follows_each_member_conformance` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::capabilities::traits::exact_projection_integration_normalizes_parameter_and_return_witness_contracts` — pass
- `semantic::capabilities::traits::exact_projection_normalization_consumes_published_associated_evidence` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_ambiguity` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_exact_enum_case_identity` — pass
- `semantic::capabilities::traits::generic_trait_associated_projection_retains_abstract_trait_arguments` — pass
- `semantic::capabilities::traits::generic_trait_header_prerequisite_unblocks_qualified_projection_alias` — pass
- `semantic::capabilities::traits::normalized_associated_projection_rejects_incompatible_witness` — pass
- `semantic::capabilities::traits::projection_normalization_propagates_cancellation_and_budget_states` — pass
- `semantic::capabilities::traits::projection_normalization_modes_preserve_symbolic_source_and_unknown_states` — pass
- `semantic::capabilities::traits::source_conformance_projection_normalizes_sibling_bindings_and_local_signatures` — pass
- `semantic::capabilities::traits::source_projection_normalization_detects_recursive_binding_cycles` — pass
- `semantic::capabilities::traits::source_conformance_projection_is_order_independent_and_cycles_are_incomplete` — pass
- `semantic::capabilities::traits::trait_associated_projection_same_spelling_is_trait_owned` — pass
- `semantic::capabilities::traits::trait_associated_projection_formation_is_source_order_independent_and_nested` — pass
- `semantic::capabilities::traits::trait_default_can_use_abstract_associated_projection_and_exact_view_normalizes_it` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::capabilities::traits::unknown_trait_associated_projection_reports_written_name` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::legacy_universe_core_path_is_not_a_dependency_sentinel` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head` — pass
- `semantic::incremental::db::base::callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing` — pass
- `semantic::incremental::db::base::reverse_invalidation_reaches_full_dependency_closure_deterministically` — pass
- `semantic::incremental::db::incremental::record_dependency_rejects_ready_but_unvalidated_dependency` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers` — pass
- `semantic::incremental::type_store_revisions::cancelled_update_preserves_last_known_good` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass
- `semantic::incremental::type_store_revisions::publication_effects_distinguish_initial_graph_build_from_body_edit` — pass
- `semantic::integration::phase_evidence::attribute_argument_roots_emit_exact_prelude_and_import_reads` — pass
- `semantic::integration::phase_evidence::attribute_argument_dynamic_trait_send_falls_back_to_runtime_imports` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass

Separate failing witness: `semantic::integration::phase_evidence::attribute_argument_selected_callable_emits_external_owner_requirement`.
204 selected executions passed; one additional failed, and one existing
benchmark was ignored. The REL-GAP-04 guard slice is qualified; universal
proof-engine resource control is not closed.

## REL-GAP-04 — exact witness resource control

Baseline `50f88bba8` plus local changes, 2026-12-15. Controlled exact
witness entry, recursive supertrait evidence, associated bindings, header
constraints and requirement signatures share caller control. Six nested
proof/projection callers migrated; deferred inherent specialization and
applicability inherit caller control. Operational failure is propagated
through recursive witness candidate resolution and lexical projection
fallback. Independent root wrappers remain.

| Gate | Result |
|---|---|
| First debug build | Blocked by concurrent artifact decoder E0618 |
| Fresh debug retry | Pass; 1m 44s including lock wait |
| New focused integration witnesses | 2 passed; 1.83s |
| Prior selected unit witnesses | 81 passed; 1.18s |
| Expanded integration selection | 125 passed; 82.44s |
| Strict private-item Rustdoc | Pass; 30.09s, no warnings |

Both new exact witness tests passed. The successful proof's measured
step count is used to check all smaller positive budgets, and inherited
witness resolution respects nested depth. The first build error was
corrected by the concurrent artifact implementer; this slice did not
edit that file. Receipt recovered after a remote connection timeout.
No pre-fix executable reproduction or performance claim. The value
classifier fit and other independent proof callers were still open at
this checkpoint. The earlier attribute-phase failure was not rerun.
Debug only; no stage or commit.

### Executed unit witnesses

- `checker::context::tests::expression_owner_stack_unwinds_in_all_build_profiles` — pass
- `checker::context::tests::dispatch_target_preserves_callable_identity` — pass
- `checker::context::tests::finalization_resource_sidecar_reports_actual_return_check_terminal` — pass
- `checker::context::tests::finalized_body_observations_include_return_contract_relation_reads` — pass
- `checker::context::tests::flow_invariant_is_recorded_before_callable_containment` — pass
- `checker::context::tests::late_blocked_relation_revokes_committed_tuple_construction` — pass
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes` — pass
- `checker::context::tests::native_availability_receipts_are_module_and_static_definition_scoped` — pass
- `checker::context::tests::present_internal_surface_route_does_not_require_callable_signature` — pass
- `checker::context::tests::published_annotation_diagnostics_join_all_error_causes` — pass
- `checker::context::tests::relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority` — pass
- `checker::context::tests::relation_authority_generations_isolate_shared_control_contexts_and_attachments` — pass
- `checker::context::tests::relation_cache_replays_exact_observations_and_leaves_uncaptured_subjects_uncaptured` — pass
- `checker::context::tests::relation_observation_conflict_rejects_cold_and_cached_evidence_without_overwriting` — pass
- `checker::context::tests::relation_observation_merge_is_atomic_on_conflicting_batch` — pass
- `checker::context::tests::native_signature_cache_restores_binders_and_isolates_incomplete_authority` — pass
- `checker::context::tests::synthesize_method_call_emits_hint_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_method_call_resolves_exact_module_function_route` — pass
- `checker::context::tests::synthesize_set_property_rejects_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_setter_routes_and_selective_setter_only_import` — pass
- `checker::context::tests::synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity` — pass
- `checker::context::tests::tracking_resolver_demands_only_a_known_deferred_static_definition` — pass
- `checker::context::tests::tracking_resolver_demands_the_exact_unready_type_member_owner` — pass
- `checker::context::tests::tracking_resolver_records_exact_missing_public_route_dependency` — pass
- `checker::context::tests::tracking_resolver_records_imported_capability_and_route_dependencies` — pass
- `checker::context::tests::unsupported_call_publishes_bottom_intrinsic_and_stops_flow` — pass
- `generic_evidence::refinement_tests::assumed_trait_default_self_matches_its_canonical_store_form_only` — pass
- `generic_evidence::refinement_tests::branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_minimize_branch_edges_before_path_length` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_prefer_lexical_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_reject_missing_and_negative_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_one_fact_and_ignore_unrelated_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_two_fact_path_deterministically` — pass
- `generic_evidence::refinement_tests::evidence_layout_follows_constraint_sequence_across_type_store_relocation` — pass
- `generic_evidence::refinement_tests::lexical_equality_is_congruent_through_applied_type_arguments` — pass
- `generic_evidence::refinement_tests::lexical_subtype_assumption_is_directional_and_respects_equivalence` — pass
- `generic_evidence::refinement_tests::nested_proof_subtype_obligation_cannot_reset_enclosing_pair_budget` — pass
- `generic_evidence::refinement_tests::proof_obligation_identity_shortcuts_respect_inherited_depth_and_cancellation` — pass
- `generic_evidence::refinement_tests::refine_type_is_independent_of_equality_direction_and_order` — pass
- `generic_evidence::refinement_tests::refine_type_keeps_parameter_cycles_symbolic_and_owner_facts_isolated` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_cancellation_and_budget_exhaustion` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_unresolved_projection_outcome` — pass
- `generic_evidence::refinement_tests::refine_type_reports_recursive_component_without_inventing_a_type` — pass
- `generic_evidence::refinement_tests::refine_type_transitive_projection_matches_parameter_under_assumed_conformance` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `checker::context::tests::scoped_native_dispatch_rebuilds_for_distinct_store_forks` — pass
- `types::relation::tests::existential_pack_charges_caller_and_preserves_depth_on_cache_hits` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass

### Executed integration witnesses

- `semantic::capabilities::authority::assumed_body_yields_satisfied_assumed_validation` — pass
- `semantic::capabilities::authority::established_body_certifies_declared_public_return_without_narrowing_api` — pass
- `semantic::capabilities::authority::invalid_tail_recovery_knowledge_is_not_published_as_proven_return` — pass
- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — pass
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — pass
- `semantic::capabilities::derived_conformance::assumed_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_conformance` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_equality` — pass
- `semantic::capabilities::derived_conformance::budget_and_cancellation_preserved_in_rule_proof` — pass
- `semantic::capabilities::derived_conformance::conditional_iterator_feeds_derived_iterable` — pass
- `semantic::capabilities::derived_conformance::derived_associated_item_normalizes_through_antecedent_evidence` — pass
- `semantic::capabilities::derived_conformance::derived_associated_iterator_is_exact_subject` — pass
- `semantic::capabilities::derived_conformance::derived_equality_solver_consumes_rule_binding` — pass
- `semantic::capabilities::derived_conformance::derived_iterator_rule_satisfies_iterable_contract_using_memoized_iterator_proof` — pass
- `semantic::capabilities::derived_conformance::derived_projection_guards_share_budget_and_absolute_depth` — pass
- `semantic::capabilities::derived_conformance::derived_projection_normalizes_inside_nested_type` — pass
- `semantic::capabilities::derived_conformance::derived_rule_failed_has_no_partial_evidence` — pass
- `semantic::capabilities::derived_conformance::dynamic_does_not_satisfy_trait_contract` — pass
- `semantic::capabilities::derived_conformance::exact_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::exact_trait_header_proof_publishes_associated_normalized_target_and_trait_arguments` — pass
- `semantic::capabilities::derived_conformance::exact_witness_normalization_consumes_proof_control` — pass
- `semantic::capabilities::derived_conformance::explicit_and_derived_exact_relation_conflict` — pass
- `semantic::capabilities::derived_conformance::explicit_trait_contract_validates_successfully` — pass
- `semantic::capabilities::derived_conformance::generic_derived_associated_projection_remains_symbolic` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_associated_binding_uses_trait_owned_requirement` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_constraint_order_is_fingerprint_stable` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_order_does_not_select_winner` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_parameter_renaming_is_semantically_equal` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_witness_does_not_enter_inherent_surface` — pass
- `semantic::capabilities::derived_conformance::guarded_generic_target_conformance_forms_rule` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_requires_consequent_trait_ownership` — pass
- `semantic::capabilities::derived_conformance::inherited_exact_witness_resolution_cannot_reset_depth_or_steps` — pass
- `semantic::capabilities::derived_conformance::mutual_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::nested_derived_chain_works` — pass
- `semantic::capabilities::derived_conformance::non_iterator_does_not_derive_iterable` — pass
- `semantic::capabilities::derived_conformance::overlapping_generic_target_rules_are_rejected` — pass
- `semantic::capabilities::derived_conformance::self_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::trait_contract_does_not_require_associated_declaration_bound_syntax` — pass
- `semantic::capabilities::derived_conformance::trait_contract_constraint_order_is_canonical` — pass
- `semantic::capabilities::derived_conformance::trait_contract_qualified_nested_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_recursive_implication_terminates_without_success` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_associated_item_mismatch` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_nonconforming_associated_iterator` — pass
- `semantic::capabilities::derived_conformance::trait_contract_unknown_own_associated_projection_diagnoses` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_associated_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_forms` — pass
- `semantic::capabilities::derived_conformance::unguarded_generic_target_conformance_is_rejected` — pass
- `semantic::capabilities::existential::any_trait_alias_forms_an_existential_type` — pass
- `semantic::capabilities::existential::associated_type_binding_in_existential_is_diagnosed` — pass
- `semantic::capabilities::existential::child_existential_widens_to_parent_existential` — pass
- `semantic::capabilities::existential::conforming_class_packs_into_existential_of_its_trait_and_supertrait` — pass
- `semantic::capabilities::existential::dispatchability_accepts_instance_only_traits_and_names_each_rejection` — pass
- `semantic::capabilities::existential::existential_does_not_expose_members_of_unrelated_traits` — pass
- `semantic::capabilities::existential::existential_identity_is_exact_trait_reference` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_trait_members` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_where_surfaces_are_visible` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_callable_and_field_signatures` — pass
- `semantic::capabilities::existential::generic_parameter_bounded_by_trait_packs_in_every_assignability_position` — pass
- `semantic::capabilities::existential::identical_existential_flow_records_no_coercion` — pass
- `semantic::capabilities::existential::multi_application_parent_is_ambiguous_through_an_existential` — pass
- `semantic::capabilities::existential::generic_pack_refreshes_when_generic_bound_changes` — pass
- `semantic::capabilities::existential::non_conforming_class_does_not_pack` — pass
- `semantic::capabilities::existential::pack_and_upcast_sites_are_recorded_in_every_assignability_position` — pass
- `semantic::capabilities::existential::parent_existential_does_not_narrow_to_child_existential` — pass
- `semantic::capabilities::existential::self_in_result_position_erases_to_the_existential` — pass
- `semantic::capabilities::existential::send_through_existential_selects_own_and_inherited_requirements` — pass
- `semantic::capabilities::existential::pack_dependency_refreshes_when_the_conformance_changes` — pass
- `semantic::capabilities::existential::type_test_against_existential_is_static_when_decided_and_diagnosed_otherwise` — pass
- `semantic::capabilities::existential::unconstrained_generic_parameter_records_no_pack_coercion` — pass
- `semantic::capabilities::existential::signature_formation_diagnostic_follows_edits_to_the_named_trait` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::existential::union_pack_records_one_coercion_and_follows_each_member_conformance` — pass
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::capabilities::traits::exact_projection_integration_normalizes_parameter_and_return_witness_contracts` — pass
- `semantic::capabilities::traits::exact_projection_normalization_consumes_published_associated_evidence` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_ambiguity` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_exact_enum_case_identity` — pass
- `semantic::capabilities::traits::generic_trait_associated_projection_retains_abstract_trait_arguments` — pass
- `semantic::capabilities::traits::generic_trait_header_prerequisite_unblocks_qualified_projection_alias` — pass
- `semantic::capabilities::traits::normalized_associated_projection_rejects_incompatible_witness` — pass
- `semantic::capabilities::traits::projection_normalization_propagates_cancellation_and_budget_states` — pass
- `semantic::capabilities::traits::projection_normalization_modes_preserve_symbolic_source_and_unknown_states` — pass
- `semantic::capabilities::traits::source_conformance_projection_normalizes_sibling_bindings_and_local_signatures` — pass
- `semantic::capabilities::traits::source_projection_normalization_detects_recursive_binding_cycles` — pass
- `semantic::capabilities::traits::source_conformance_projection_is_order_independent_and_cycles_are_incomplete` — pass
- `semantic::capabilities::traits::trait_associated_projection_same_spelling_is_trait_owned` — pass
- `semantic::capabilities::traits::trait_associated_projection_formation_is_source_order_independent_and_nested` — pass
- `semantic::capabilities::traits::trait_default_can_use_abstract_associated_projection_and_exact_view_normalizes_it` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::capabilities::traits::unknown_trait_associated_projection_reports_written_name` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::legacy_universe_core_path_is_not_a_dependency_sentinel` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head` — pass
- `semantic::incremental::db::base::callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing` — pass
- `semantic::incremental::db::base::reverse_invalidation_reaches_full_dependency_closure_deterministically` — pass
- `semantic::incremental::db::incremental::record_dependency_rejects_ready_but_unvalidated_dependency` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers` — pass
- `semantic::incremental::type_store_revisions::cancelled_update_preserves_last_known_good` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass
- `semantic::incremental::type_store_revisions::publication_effects_distinguish_initial_graph_build_from_body_edit` — pass
- `semantic::integration::phase_evidence::attribute_argument_roots_emit_exact_prelude_and_import_reads` — pass
- `semantic::integration::phase_evidence::attribute_argument_dynamic_trait_send_falls_back_to_runtime_imports` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass

206 selected executions passed.

## REL-GAP-04 — controlled classifier evaluation

Baseline `50f88bba8` plus local worktree changes, 2026-12-15.
`types/fits.rs` separates `Fit` from `FitStop`; exact proof and
applicability consumers in `impls.rs` use controlled value-binding
fits. The caller budget, cancellation, inherited depth and pair ownership
survive compound classifier traversal, dependent telescopes and nested
subtype checks. Only definitive relation mismatch can establish a
negative domain fit; unresolved relation refutations stay residual.
Independent formation wrappers retain the three-way interface and project
operational stops to Unknown. No universal formation or static classifier
synthesis control claim.

| Gate | Result |
|---|---|
| Fresh debug library/integration build | Pass; 1m 31s including lock wait |
| New classifier witnesses | 3 unit + 1 integration passed |
| All fit unit tests | 7 passed |
| Expanded unit selection | 88 passed; 1.35s |
| Expanded integration selection | 133 passed, 2 failed; 94.29s |
| Strict private-item Rustdoc | Pass; 2m 14s including shared Cargo lock wait, no warnings |
| Architecture links, whitespace, targeted diff | Pass |

All 206 prior exact-witness selection tests and the new focused
classifier tests passed in the expanded selection. Both added failing
const-data witnesses stop during workspace analysis, before their
intended assertions, with `symbolic static constant has no stable project identity`
from `db/static_fingerprint.rs::constant_owner`, which rejects a resolved
project missing from the fingerprint encoder's project registry. The
generic-target failure was independently reproduced. No matching
pre-change executable comparison was made, so the causal relation to
this tranche is unresolved. The previously open attribute-phase failure
was not rerun. No assertions weakened, no static fingerprint code
changed, no release build, no stage/commit.

### Executed unit witnesses
- `checker::context::tests::expression_owner_stack_unwinds_in_all_build_profiles` — pass
- `checker::context::tests::dispatch_target_preserves_callable_identity` — pass
- `checker::context::tests::finalization_resource_sidecar_reports_actual_return_check_terminal` — pass
- `checker::context::tests::finalized_body_observations_include_return_contract_relation_reads` — pass
- `checker::context::tests::flow_invariant_is_recorded_before_callable_containment` — pass
- `checker::context::tests::late_blocked_relation_revokes_committed_tuple_construction` — pass
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes` — pass
- `checker::context::tests::native_availability_receipts_are_module_and_static_definition_scoped` — pass
- `checker::context::tests::present_internal_surface_route_does_not_require_callable_signature` — pass
- `checker::context::tests::published_annotation_diagnostics_join_all_error_causes` — pass
- `checker::context::tests::relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority` — pass
- `checker::context::tests::relation_authority_generations_isolate_shared_control_contexts_and_attachments` — pass
- `checker::context::tests::relation_cache_replays_exact_observations_and_leaves_uncaptured_subjects_uncaptured` — pass
- `checker::context::tests::relation_observation_conflict_rejects_cold_and_cached_evidence_without_overwriting` — pass
- `checker::context::tests::relation_observation_merge_is_atomic_on_conflicting_batch` — pass
- `checker::context::tests::native_signature_cache_restores_binders_and_isolates_incomplete_authority` — pass
- `checker::context::tests::synthesize_method_call_emits_hint_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_method_call_resolves_exact_module_function_route` — pass
- `checker::context::tests::synthesize_set_property_rejects_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_setter_routes_and_selective_setter_only_import` — pass
- `checker::context::tests::synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity` — pass
- `checker::context::tests::tracking_resolver_demands_only_a_known_deferred_static_definition` — pass
- `checker::context::tests::tracking_resolver_demands_the_exact_unready_type_member_owner` — pass
- `checker::context::tests::tracking_resolver_records_exact_missing_public_route_dependency` — pass
- `checker::context::tests::tracking_resolver_records_imported_capability_and_route_dependencies` — pass
- `checker::context::tests::unsupported_call_publishes_bottom_intrinsic_and_stops_flow` — pass
- `generic_evidence::refinement_tests::assumed_trait_default_self_matches_its_canonical_store_form_only` — pass
- `checker::context::tests::scoped_native_dispatch_rebuilds_for_distinct_store_forks` — pass
- `generic_evidence::refinement_tests::branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_prefer_lexical_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_reject_missing_and_negative_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_minimize_branch_edges_before_path_length` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_one_fact_and_ignore_unrelated_facts` — pass
- `generic_evidence::refinement_tests::evidence_layout_follows_constraint_sequence_across_type_store_relocation` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_two_fact_path_deterministically` — pass
- `generic_evidence::refinement_tests::lexical_equality_is_congruent_through_applied_type_arguments` — pass
- `generic_evidence::refinement_tests::lexical_subtype_assumption_is_directional_and_respects_equivalence` — pass
- `generic_evidence::refinement_tests::nested_proof_subtype_obligation_cannot_reset_enclosing_pair_budget` — pass
- `generic_evidence::refinement_tests::proof_obligation_identity_shortcuts_respect_inherited_depth_and_cancellation` — pass
- `generic_evidence::refinement_tests::refine_type_keeps_parameter_cycles_symbolic_and_owner_facts_isolated` — pass
- `generic_evidence::refinement_tests::refine_type_is_independent_of_equality_direction_and_order` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_cancellation_and_budget_exhaustion` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_unresolved_projection_outcome` — pass
- `generic_evidence::refinement_tests::refine_type_reports_recursive_component_without_inventing_a_type` — pass
- `generic_evidence::refinement_tests::refine_type_transitive_projection_matches_parameter_under_assumed_conformance` — pass
- `types::fits::tests::const_int_fits_int_through_the_legacy_bridge` — pass
- `types::fits::tests::application_rejects_wrong_kind_and_wrong_value_and_types_the_result` — pass
- `types::fits::tests::controlled_classifier_compounds_do_not_mask_operational_failure` — pass
- `types::fits::tests::controlled_telescope_retains_pair_allowance_and_cumulative_steps` — pass
- `types::fits::tests::controlled_value_fit_preserves_nested_relation_budget_and_depth` — pass
- `types::fits::tests::static_value_fits_intersection_conjunctively` — pass
- `types::fits::tests::type_kind_term_fits_type_classifier_and_rejects_value_classifier` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::existential_pack_charges_caller_and_preserves_depth_on_cache_hits` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass

### Executed integration witnesses
- `semantic::capabilities::authority::assumed_body_yields_satisfied_assumed_validation` — pass
- `semantic::capabilities::authority::established_body_certifies_declared_public_return_without_narrowing_api` — pass
- `semantic::capabilities::authority::invalid_tail_recovery_knowledge_is_not_published_as_proven_return` — pass
- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — pass
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — pass
- `semantic::capabilities::derived_conformance::assumed_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_conformance` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_equality` — pass
- `semantic::capabilities::derived_conformance::budget_and_cancellation_preserved_in_rule_proof` — pass
- `semantic::capabilities::derived_conformance::conditional_iterator_feeds_derived_iterable` — pass
- `semantic::capabilities::derived_conformance::derived_associated_item_normalizes_through_antecedent_evidence` — pass
- `semantic::capabilities::derived_conformance::derived_associated_iterator_is_exact_subject` — pass
- `semantic::capabilities::derived_conformance::derived_equality_solver_consumes_rule_binding` — pass
- `semantic::capabilities::derived_conformance::derived_iterator_rule_satisfies_iterable_contract_using_memoized_iterator_proof` — pass
- `semantic::capabilities::derived_conformance::derived_projection_guards_share_budget_and_absolute_depth` — pass
- `semantic::capabilities::derived_conformance::derived_projection_normalizes_inside_nested_type` — pass
- `semantic::capabilities::derived_conformance::derived_rule_failed_has_no_partial_evidence` — pass
- `semantic::capabilities::derived_conformance::dynamic_does_not_satisfy_trait_contract` — pass
- `semantic::capabilities::derived_conformance::exact_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::exact_trait_header_proof_publishes_associated_normalized_target_and_trait_arguments` — pass
- `semantic::capabilities::derived_conformance::exact_value_classifier_proof_preserves_operational_outcomes` — pass
- `semantic::capabilities::derived_conformance::exact_witness_normalization_consumes_proof_control` — pass
- `semantic::capabilities::derived_conformance::explicit_and_derived_exact_relation_conflict` — pass
- `semantic::capabilities::derived_conformance::explicit_trait_contract_validates_successfully` — pass
- `semantic::capabilities::derived_conformance::generic_derived_associated_projection_remains_symbolic` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_associated_binding_uses_trait_owned_requirement` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_constraint_order_is_fingerprint_stable` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_order_does_not_select_winner` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_parameter_renaming_is_semantically_equal` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_witness_does_not_enter_inherent_surface` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_requires_consequent_trait_ownership` — pass
- `semantic::capabilities::derived_conformance::guarded_generic_target_conformance_forms_rule` — pass
- `semantic::capabilities::derived_conformance::inherited_exact_witness_resolution_cannot_reset_depth_or_steps` — pass
- `semantic::capabilities::derived_conformance::mutual_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::nested_derived_chain_works` — pass
- `semantic::capabilities::derived_conformance::non_iterator_does_not_derive_iterable` — pass
- `semantic::capabilities::derived_conformance::overlapping_generic_target_rules_are_rejected` — pass
- `semantic::capabilities::derived_conformance::self_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::trait_contract_does_not_require_associated_declaration_bound_syntax` — pass
- `semantic::capabilities::derived_conformance::trait_contract_constraint_order_is_canonical` — pass
- `semantic::capabilities::derived_conformance::trait_contract_qualified_nested_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_recursive_implication_terminates_without_success` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_associated_item_mismatch` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_nonconforming_associated_iterator` — pass
- `semantic::capabilities::derived_conformance::trait_contract_unknown_own_associated_projection_diagnoses` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_associated_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_forms` — pass
- `semantic::capabilities::derived_conformance::unguarded_generic_target_conformance_is_rejected` — pass
- `semantic::capabilities::existential::any_trait_alias_forms_an_existential_type` — pass
- `semantic::capabilities::existential::associated_type_binding_in_existential_is_diagnosed` — pass
- `semantic::capabilities::existential::child_existential_widens_to_parent_existential` — pass
- `semantic::capabilities::existential::conforming_class_packs_into_existential_of_its_trait_and_supertrait` — pass
- `semantic::capabilities::existential::dispatchability_accepts_instance_only_traits_and_names_each_rejection` — pass
- `semantic::capabilities::existential::existential_does_not_expose_members_of_unrelated_traits` — pass
- `semantic::capabilities::existential::existential_identity_is_exact_trait_reference` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_trait_members` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_where_surfaces_are_visible` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_callable_and_field_signatures` — pass
- `semantic::capabilities::existential::generic_parameter_bounded_by_trait_packs_in_every_assignability_position` — pass
- `semantic::capabilities::existential::identical_existential_flow_records_no_coercion` — pass
- `semantic::capabilities::existential::multi_application_parent_is_ambiguous_through_an_existential` — pass
- `semantic::capabilities::existential::non_conforming_class_does_not_pack` — pass
- `semantic::capabilities::existential::generic_pack_refreshes_when_generic_bound_changes` — pass
- `semantic::capabilities::existential::pack_and_upcast_sites_are_recorded_in_every_assignability_position` — pass
- `semantic::capabilities::existential::parent_existential_does_not_narrow_to_child_existential` — pass
- `semantic::capabilities::existential::self_in_result_position_erases_to_the_existential` — pass
- `semantic::capabilities::existential::send_through_existential_selects_own_and_inherited_requirements` — pass
- `semantic::capabilities::existential::pack_dependency_refreshes_when_the_conformance_changes` — pass
- `semantic::capabilities::existential::type_test_against_existential_is_static_when_decided_and_diagnosed_otherwise` — pass
- `semantic::capabilities::existential::unconstrained_generic_parameter_records_no_pack_coercion` — pass
- `semantic::capabilities::existential::signature_formation_diagnostic_follows_edits_to_the_named_trait` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::existential::union_pack_records_one_coercion_and_follows_each_member_conformance` — pass
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::capabilities::traits::distinct_literal_trait_arguments_select_distinct_coherent_heads` — pass
- `semantic::capabilities::traits::exact_projection_integration_normalizes_parameter_and_return_witness_contracts` — pass
- `semantic::capabilities::traits::exact_projection_normalization_consumes_published_associated_evidence` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_ambiguity` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_exact_enum_case_identity` — pass
- `semantic::capabilities::traits::generic_trait_associated_projection_retains_abstract_trait_arguments` — pass
- `semantic::capabilities::traits::generic_trait_bounds_preserve_and_validate_literal_arguments` — pass
- `semantic::capabilities::traits::generic_trait_call_publishes_selected_witness_binders_and_checked_proofs` — pass
- `semantic::capabilities::traits::generic_trait_header_prerequisite_unblocks_qualified_projection_alias` — pass
- `semantic::capabilities::traits::generic_trait_witness_binding_transport_does_not_bypass_requirement_bounds` — pass
- `semantic::capabilities::traits::normalized_associated_projection_rejects_incompatible_witness` — pass
- `semantic::capabilities::traits::projection_normalization_propagates_cancellation_and_budget_states` — pass
- `semantic::capabilities::traits::projection_normalization_modes_preserve_symbolic_source_and_unknown_states` — pass
- `semantic::capabilities::traits::runtime_only_data_trait_classifier_is_rejected_before_evidence_publication` — pass
- `semantic::capabilities::traits::source_conformance_projection_normalizes_sibling_bindings_and_local_signatures` — pass
- `semantic::capabilities::traits::source_projection_normalization_detects_recursive_binding_cycles` — pass
- `semantic::capabilities::traits::source_conformance_projection_is_order_independent_and_cycles_are_incomplete` — pass
- `semantic::capabilities::traits::trait_associated_projection_same_spelling_is_trait_owned` — pass
- `semantic::capabilities::traits::trait_associated_projection_formation_is_source_order_independent_and_nested` — pass
- `semantic::capabilities::traits::trait_default_can_use_abstract_associated_projection_and_exact_view_normalizes_it` — pass
- `semantic::capabilities::traits::trait_literal_is_validated_against_its_value_classifier` — pass
- `semantic::capabilities::traits::trait_property_accepts_explicit_ordinary_getter_and_setter_witnesses` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::capabilities::traits::unknown_trait_associated_projection_reports_written_name` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::legacy_universe_core_path_is_not_a_dependency_sentinel` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head` — pass
- `semantic::incremental::db::base::callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing` — pass
- `semantic::incremental::db::base::reverse_invalidation_reaches_full_dependency_closure_deterministically` — pass
- `semantic::incremental::db::incremental::record_dependency_rejects_ready_but_unvalidated_dependency` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers` — pass
- `semantic::incremental::type_store_revisions::cancelled_update_preserves_last_known_good` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass
- `semantic::incremental::type_store_revisions::publication_effects_distinguish_initial_graph_build_from_body_edit` — pass
- `semantic::integration::phase_evidence::attribute_argument_roots_emit_exact_prelude_and_import_reads` — pass
- `semantic::integration::phase_evidence::attribute_argument_dynamic_trait_send_falls_back_to_runtime_imports` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass

### Open integration failures
- `semantic::capabilities::traits::const_data_qualified_variant_source_form_matches_canonical_value_and_bounds` — workspace analysis failed before witness assertions
- `semantic::capabilities::traits::const_data_trait_argument_matches_the_same_value_in_a_generic_target` — workspace analysis failed before witness assertions

221 selected executions passed, 2 failed.

## REL-GAP-05 — definitive-negative authority

Baseline `50f88bba8` plus local worktree changes, 2026-12-15.
Production changes: `types/outcome.rs`, `types/relation.rs`,
`generic_evidence.rs`, `impls.rs`, `checker/context.rs`,
`checker/binding.rs`, and `checker/field_lifecycle.rs`. The definitive
mismatch classification is centralized on RelationFailure. Raw variant
inspection remains compatible; normalized semantic outcomes preserve
legacy cycle/depth as recursive blockage and Custom messages as opaque
blockage. Ordinary root/nested/cached subtype boundaries and selected
consumer projections use the normalization. Generic noncanonical subtype
obligations block. Unavailable existential authority, failed supertrait
closure, incomplete and ambiguous conformance evidence cannot establish
a negative pack/upcast result. Record absence requires definitive key
refutation; fixed-row and anonymous-tail conjunctions retain the existing
reducer's unresolved-branch continuation and operational stop semantics.
Portable explanation encodings are unchanged.

| Gate | Result |
|---|---|
| Initial debug compilation | Pass; 1m 20s |
| Intermediate witness build | E0282 in new test, corrected explicit result type |
| Final fresh debug library/integration build | Pass; 2m 33s including lock wait |
| New focused unit witnesses | 5 passed; 0.01s |
| Expanded unit selection | 108 passed; 1.21s |
| Expanded integration selection | 151 passed; 90.76s |
| Strict private-item Rustdoc | Pass; 3m 07s including lock wait, no warnings |
| Architecture links, whitespace and targeted diff | Pass |

The 259 selected executions are green; prior passing classifier selection
is included. The five new witnesses exercise raw failure projection,
noncanonical generic obligations, binding consistency, authority-free
existential blockage/cache exclusion, and record conjunction with an
early blocked field and a later definitive mismatch. Incomplete/ambiguous
proof outcomes and other migrated consumer projections are source-inspected
and regression-covered but not independently isolated in new fixtures.
No pre-fix executable reproduction, full-suite or performance claim.
Known open attribute-phase and two static-project-identity witnesses were
not rerun. Broader route/dynamic classification, incomplete competing
conformance candidate selection, static/inference consumers and other
rule-specific reductions remain open. Debug only; configured sccache
and Rust flags preserved. No staging, commit, or release build.

### Executed unit witnesses

- `checker::binding::binding_control_tests::binding_relation_cannot_publish_unresolved_refutation_as_mismatch` — pass
- `checker::binding::binding_control_tests::reconcile_binding_contract_with_control_preserves_cancelled_and_budget` — pass
- `checker::context::tests::expression_owner_stack_unwinds_in_all_build_profiles` — pass
- `checker::context::tests::dispatch_target_preserves_callable_identity` — pass
- `checker::context::tests::finalization_resource_sidecar_reports_actual_return_check_terminal` — pass
- `checker::context::tests::finalized_body_observations_include_return_contract_relation_reads` — pass
- `checker::context::tests::flow_invariant_is_recorded_before_callable_containment` — pass
- `checker::context::tests::late_blocked_relation_revokes_committed_tuple_construction` — pass
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes` — pass
- `checker::context::tests::native_availability_receipts_are_module_and_static_definition_scoped` — pass
- `checker::context::tests::present_internal_surface_route_does_not_require_callable_signature` — pass
- `checker::context::tests::published_annotation_diagnostics_join_all_error_causes` — pass
- `checker::context::tests::relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority` — pass
- `checker::context::tests::relation_authority_generations_isolate_shared_control_contexts_and_attachments` — pass
- `checker::context::tests::relation_cache_replays_exact_observations_and_leaves_uncaptured_subjects_uncaptured` — pass
- `checker::context::tests::relation_observation_conflict_rejects_cold_and_cached_evidence_without_overwriting` — pass
- `checker::context::tests::relation_observation_merge_is_atomic_on_conflicting_batch` — pass
- `checker::context::tests::native_signature_cache_restores_binders_and_isolates_incomplete_authority` — pass
- `checker::context::tests::synthesize_method_call_emits_hint_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_method_call_resolves_exact_module_function_route` — pass
- `checker::context::tests::synthesize_set_property_rejects_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_setter_routes_and_selective_setter_only_import` — pass
- `checker::context::tests::synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity` — pass
- `checker::context::tests::tracking_resolver_demands_only_a_known_deferred_static_definition` — pass
- `checker::context::tests::tracking_resolver_demands_the_exact_unready_type_member_owner` — pass
- `checker::context::tests::tracking_resolver_records_exact_missing_public_route_dependency` — pass
- `checker::context::tests::tracking_resolver_records_imported_capability_and_route_dependencies` — pass
- `checker::context::tests::unsupported_call_publishes_bottom_intrinsic_and_stops_flow` — pass
- `generic_evidence::refinement_tests::assumed_trait_default_self_matches_its_canonical_store_form_only` — pass
- `generic_evidence::refinement_tests::branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_minimize_branch_edges_before_path_length` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_prefer_lexical_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_reject_missing_and_negative_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_one_fact_and_ignore_unrelated_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_two_fact_path_deterministically` — pass
- `checker::context::tests::scoped_native_dispatch_rebuilds_for_distinct_store_forks` — pass
- `generic_evidence::refinement_tests::lexical_equality_is_congruent_through_applied_type_arguments` — pass
- `generic_evidence::refinement_tests::lexical_subtype_assumption_is_directional_and_respects_equivalence` — pass
- `generic_evidence::refinement_tests::evidence_layout_follows_constraint_sequence_across_type_store_relocation` — pass
- `generic_evidence::refinement_tests::noncanonical_subtype_obligation_and_legacy_failure_remain_blocked` — pass
- `generic_evidence::refinement_tests::nested_proof_subtype_obligation_cannot_reset_enclosing_pair_budget` — pass
- `generic_evidence::refinement_tests::proof_obligation_identity_shortcuts_respect_inherited_depth_and_cancellation` — pass
- `generic_evidence::refinement_tests::refine_type_keeps_parameter_cycles_symbolic_and_owner_facts_isolated` — pass
- `generic_evidence::refinement_tests::refine_type_is_independent_of_equality_direction_and_order` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_cancellation_and_budget_exhaustion` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_unresolved_projection_outcome` — pass
- `generic_evidence::refinement_tests::refine_type_reports_recursive_component_without_inventing_a_type` — pass
- `generic_evidence::refinement_tests::refine_type_transitive_projection_matches_parameter_under_assumed_conformance` — pass
- `impls::completeness_tests::completeness_maps_each_non_proven_state_without_collapsing_it` — pass
- `impls::completeness_tests::directional_value_binder_is_rigid_and_candidate_failure_is_atomic` — pass
- `impls::completeness_tests::enum_root_native_anchor_is_concrete_behavior_not_requirement` — pass
- `impls::completeness_tests::inherent_native_anchor_reaches_source_signature_validation` — pass
- `impls::completeness_tests::inherent_sum_root_matches_applied_case_without_erasing_variant_heads` — pass
- `impls::completeness_tests::terminal_state_retains_the_stronger_query_outcome` — pass
- `types::fits::tests::application_rejects_wrong_kind_and_wrong_value_and_types_the_result` — pass
- `types::fits::tests::const_int_fits_int_through_the_legacy_bridge` — pass
- `types::fits::tests::controlled_classifier_compounds_do_not_mask_operational_failure` — pass
- `types::fits::tests::controlled_telescope_retains_pair_allowance_and_cumulative_steps` — pass
- `types::fits::tests::controlled_value_fit_preserves_nested_relation_budget_and_depth` — pass
- `types::fits::tests::static_value_fits_intersection_conjunctively` — pass
- `types::fits::tests::type_kind_term_fits_type_classifier_and_rejects_value_classifier` — pass
- `types::relation::family_variance_tests::bound_family_covariance_uses_selector_keyed_fragment_subtyping` — pass
- `types::relation::family_variance_tests::declared_rest_family_restriction_retains_only_authenticated_domains` — pass
- `types::relation::family_variance_tests::exact_family_restriction_certifies_only_visible_required_scope` — pass
- `types::relation::family_variance_tests::exact_method_parameters_remain_invariant` — pass
- `types::relation::family_variance_tests::family_covariance_respects_closed_surface_exactness` — pass
- `types::relation::family_variance_tests::family_restriction_coverage_ignores_optional_requested_entries` — pass
- `types::relation::family_variance_tests::unbound_family_receiver_and_fragment_variance_are_independent` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::existential_pack_charges_caller_and_preserves_depth_on_cache_hits` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::legacy_refutations_are_not_negative_authority` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::record_conjunction_preserves_later_definitive_mismatch_after_blocked_field` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `impls::completeness_tests::conformance_index_differential_and_scaling_parity` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::unavailable_existential_authority_is_not_a_definitive_refutation` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass

### Executed integration witnesses

- `semantic::capabilities::authority::assumed_body_yields_satisfied_assumed_validation` — pass
- `semantic::capabilities::authority::established_body_certifies_declared_public_return_without_narrowing_api` — pass
- `semantic::capabilities::authority::invalid_tail_recovery_knowledge_is_not_published_as_proven_return` — pass
- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — pass
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — pass
- `semantic::capabilities::derived_conformance::assumed_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_conformance` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_equality` — pass
- `semantic::capabilities::derived_conformance::budget_and_cancellation_preserved_in_rule_proof` — pass
- `semantic::capabilities::derived_conformance::conditional_iterator_feeds_derived_iterable` — pass
- `semantic::capabilities::derived_conformance::derived_associated_item_normalizes_through_antecedent_evidence` — pass
- `semantic::capabilities::derived_conformance::derived_associated_iterator_is_exact_subject` — pass
- `semantic::capabilities::derived_conformance::derived_equality_solver_consumes_rule_binding` — pass
- `semantic::capabilities::derived_conformance::derived_iterator_rule_satisfies_iterable_contract_using_memoized_iterator_proof` — pass
- `semantic::capabilities::derived_conformance::derived_projection_guards_share_budget_and_absolute_depth` — pass
- `semantic::capabilities::derived_conformance::derived_projection_normalizes_inside_nested_type` — pass
- `semantic::capabilities::derived_conformance::derived_rule_failed_has_no_partial_evidence` — pass
- `semantic::capabilities::derived_conformance::dynamic_does_not_satisfy_trait_contract` — pass
- `semantic::capabilities::derived_conformance::exact_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::exact_trait_header_proof_publishes_associated_normalized_target_and_trait_arguments` — pass
- `semantic::capabilities::derived_conformance::exact_value_classifier_proof_preserves_operational_outcomes` — pass
- `semantic::capabilities::derived_conformance::exact_witness_normalization_consumes_proof_control` — pass
- `semantic::capabilities::derived_conformance::explicit_and_derived_exact_relation_conflict` — pass
- `semantic::capabilities::derived_conformance::explicit_trait_contract_validates_successfully` — pass
- `semantic::capabilities::derived_conformance::generic_derived_associated_projection_remains_symbolic` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_associated_binding_uses_trait_owned_requirement` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_constraint_order_is_fingerprint_stable` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_order_does_not_select_winner` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_parameter_renaming_is_semantically_equal` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_witness_does_not_enter_inherent_surface` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_requires_consequent_trait_ownership` — pass
- `semantic::capabilities::derived_conformance::guarded_generic_target_conformance_forms_rule` — pass
- `semantic::capabilities::derived_conformance::inherited_exact_witness_resolution_cannot_reset_depth_or_steps` — pass
- `semantic::capabilities::derived_conformance::mutual_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::nested_derived_chain_works` — pass
- `semantic::capabilities::derived_conformance::non_iterator_does_not_derive_iterable` — pass
- `semantic::capabilities::derived_conformance::overlapping_generic_target_rules_are_rejected` — pass
- `semantic::capabilities::derived_conformance::self_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::trait_contract_does_not_require_associated_declaration_bound_syntax` — pass
- `semantic::capabilities::derived_conformance::trait_contract_constraint_order_is_canonical` — pass
- `semantic::capabilities::derived_conformance::trait_contract_qualified_nested_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_recursive_implication_terminates_without_success` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_associated_item_mismatch` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_nonconforming_associated_iterator` — pass
- `semantic::capabilities::derived_conformance::trait_contract_unknown_own_associated_projection_diagnoses` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_associated_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_forms` — pass
- `semantic::capabilities::derived_conformance::unguarded_generic_target_conformance_is_rejected` — pass
- `semantic::capabilities::existential::any_trait_alias_forms_an_existential_type` — pass
- `semantic::capabilities::existential::associated_type_binding_in_existential_is_diagnosed` — pass
- `semantic::capabilities::existential::child_existential_widens_to_parent_existential` — pass
- `semantic::capabilities::existential::conforming_class_packs_into_existential_of_its_trait_and_supertrait` — pass
- `semantic::capabilities::existential::dispatchability_accepts_instance_only_traits_and_names_each_rejection` — pass
- `semantic::capabilities::existential::existential_does_not_expose_members_of_unrelated_traits` — pass
- `semantic::capabilities::existential::existential_identity_is_exact_trait_reference` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_trait_members` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_where_surfaces_are_visible` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_callable_and_field_signatures` — pass
- `semantic::capabilities::existential::generic_parameter_bounded_by_trait_packs_in_every_assignability_position` — pass
- `semantic::capabilities::existential::identical_existential_flow_records_no_coercion` — pass
- `semantic::capabilities::existential::multi_application_parent_is_ambiguous_through_an_existential` — pass
- `semantic::capabilities::existential::non_conforming_class_does_not_pack` — pass
- `semantic::capabilities::existential::generic_pack_refreshes_when_generic_bound_changes` — pass
- `semantic::capabilities::existential::pack_and_upcast_sites_are_recorded_in_every_assignability_position` — pass
- `semantic::capabilities::existential::parent_existential_does_not_narrow_to_child_existential` — pass
- `semantic::capabilities::existential::self_in_result_position_erases_to_the_existential` — pass
- `semantic::capabilities::existential::send_through_existential_selects_own_and_inherited_requirements` — pass
- `semantic::capabilities::existential::pack_dependency_refreshes_when_the_conformance_changes` — pass
- `semantic::capabilities::existential::type_test_against_existential_is_static_when_decided_and_diagnosed_otherwise` — pass
- `semantic::capabilities::existential::unconstrained_generic_parameter_records_no_pack_coercion` — pass
- `semantic::capabilities::existential::signature_formation_diagnostic_follows_edits_to_the_named_trait` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::existential::union_pack_records_one_coercion_and_follows_each_member_conformance` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::capabilities::traits::distinct_literal_trait_arguments_select_distinct_coherent_heads` — pass
- `semantic::capabilities::traits::exact_projection_integration_normalizes_parameter_and_return_witness_contracts` — pass
- `semantic::capabilities::traits::exact_projection_normalization_consumes_published_associated_evidence` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_ambiguity` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_exact_enum_case_identity` — pass
- `semantic::capabilities::traits::generic_trait_associated_projection_retains_abstract_trait_arguments` — pass
- `semantic::capabilities::traits::generic_trait_bounds_preserve_and_validate_literal_arguments` — pass
- `semantic::capabilities::traits::generic_trait_call_publishes_selected_witness_binders_and_checked_proofs` — pass
- `semantic::capabilities::traits::generic_trait_header_prerequisite_unblocks_qualified_projection_alias` — pass
- `semantic::capabilities::traits::generic_trait_witness_binding_transport_does_not_bypass_requirement_bounds` — pass
- `semantic::capabilities::traits::normalized_associated_projection_rejects_incompatible_witness` — pass
- `semantic::capabilities::traits::projection_normalization_propagates_cancellation_and_budget_states` — pass
- `semantic::capabilities::traits::projection_normalization_modes_preserve_symbolic_source_and_unknown_states` — pass
- `semantic::capabilities::traits::runtime_only_data_trait_classifier_is_rejected_before_evidence_publication` — pass
- `semantic::capabilities::traits::source_conformance_projection_normalizes_sibling_bindings_and_local_signatures` — pass
- `semantic::capabilities::traits::source_projection_normalization_detects_recursive_binding_cycles` — pass
- `semantic::capabilities::traits::source_conformance_projection_is_order_independent_and_cycles_are_incomplete` — pass
- `semantic::capabilities::traits::trait_associated_projection_same_spelling_is_trait_owned` — pass
- `semantic::capabilities::traits::trait_associated_projection_formation_is_source_order_independent_and_nested` — pass
- `semantic::capabilities::traits::trait_default_can_use_abstract_associated_projection_and_exact_view_normalizes_it` — pass
- `semantic::capabilities::traits::trait_literal_is_validated_against_its_value_classifier` — pass
- `semantic::capabilities::traits::trait_property_accepts_explicit_ordinary_getter_and_setter_witnesses` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::foundations::binding_contracts::eligible_no_evidence_receives_assumption_but_coverage_gap_does_not` — pass
- `semantic::foundations::binding_contracts::established_actual_is_retained_and_validated_against_contract` — pass
- `semantic::foundations::binding_contracts::no_contract_keeps_current_fact_unconstrained` — pass
- `semantic::foundations::binding_contracts::refuted_contract_does_not_replace_actual_knowledge` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::capabilities::traits::unknown_trait_associated_projection_reports_written_name` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::foundations::record_rows_field_keys::anonymous_record_key_domains_retain_distinct_canonical_row_and_type_identities` — pass
- `semantic::foundations::record_rows_field_keys::canonical_row_identity_is_order_independent_for_mixed_field_keys` — pass
- `semantic::foundations::record_rows_field_keys::canonical_row_rejects_exact_duplicates_for_every_field_key_kind` — pass
- `semantic::foundations::record_rows_field_keys::covering_materialization_recurses_through_row_projection_carriers` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_union_with_unresolved_parameter_does_not_claim_absence` — pass
- `semantic::foundations::record_rows_field_keys::lookup_unordered_field_distinguishes_fixed_tail_absent_and_unknown` — pass
- `semantic::foundations::record_rows_field_keys::self_specialization_recurses_through_all_record_row_carriers` — pass
- `semantic::foundations::record_rows_field_keys::self_specialization_recurses_through_generic_constraint_trait_arguments` — pass
- `semantic::foundations::record_rows_field_keys::solver_correspondence_handles_ten_thousand_field_prefixes` — pass
- `semantic::foundations::record_rows_field_keys::solver_lacks_preserve_exact_identity_for_all_field_key_kinds` — pass
- `semantic::foundations::record_rows_field_keys::solver_merges_mixed_canonical_prefixes_and_keeps_same_text_keys_distinct` — pass
- `semantic::foundations::record_rows_field_keys::subtype_checks_fixed_keys_and_row_tails_against_key_domains` — pass
- `semantic::foundations::record_rows_field_keys::subtype_optional_absence_uses_source_tail_key_membership` — pass
- `semantic::foundations::record_rows_field_keys::tail_key_and_value_domains_are_retained_and_must_be_proper_types` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::legacy_universe_core_path_is_not_a_dependency_sentinel` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head` — pass
- `semantic::incremental::db::base::callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing` — pass
- `semantic::incremental::db::base::reverse_invalidation_reaches_full_dependency_closure_deterministically` — pass
- `semantic::incremental::db::incremental::record_dependency_rejects_ready_but_unvalidated_dependency` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers` — pass
- `semantic::incremental::type_store_revisions::cancelled_update_preserves_last_known_good` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass
- `semantic::incremental::type_store_revisions::publication_effects_distinguish_initial_graph_build_from_body_edit` — pass
- `semantic::integration::phase_evidence::attribute_argument_roots_emit_exact_prelude_and_import_reads` — pass
- `semantic::integration::phase_evidence::attribute_argument_dynamic_trait_send_falls_back_to_runtime_imports` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass

259 selected executions passed.

## REL-GAP-05 — candidate uniqueness and route-order authority

Baseline `50f88bba8` plus local worktree changes, 2026-12-15.
Production changes: `generic_evidence.rs` and `routes.rs`. Collected
conformance candidates are classified as a selection judgment, not
an existential disjunction: a single success requires exclusion of
all examined competitors. Operational terminals retain precedence,
multiple successes establish conflict, existing conflict/ambiguity
results survive, and residual candidate evidence prevents unique
publication. Inherited exact success contributes its source impl ID.
NotProven and Ambiguous equality proof results project to blocked
obligations rather than Missing. Route subtype comparison uses the
definitive mismatch predicate, preserves dynamic as undecided, and
reduces two independent directional slot conjunctions while stopping
on encountered operational failure. Existing public three-state
route API and portable products are unchanged.

| Gate | Result |
|---|---|
| Initial debug build | Pass; 1m 21s |
| Final fresh debug library/integration build | Pass; 1m 54s including lock wait |
| New witnesses | 3 unit and 1 integration passed |
| Expanded unit selection | 111 passed; 1.48s |
| Expanded integration selection | 166 passed; 91.49s |
| Strict private-item Rustdoc | Pass; 1m 26s including lock wait, no warnings |
| Separate recheck of known failures | 3 reproduced; 5.78s |
| Architecture links, whitespace and targeted diff | Pass |

The prior 259 passing executions are included. The new source-level
fixture uses the same published Target rule and exact witness in two
local proof indexes: an absent Guard rule permits unique success, and
a recursive Guard rule blocks selection. Existing explicit/derived
conflict fixture still passes. Unit witnesses exercise the candidate
outcome matrix and route projection, including operational stops,
and two overlapping incomparable union domains following an unresolved
slot. Route oracle and dispatch differential selections passed. No
pre-fix executable comparison, full-suite or performance claim.
Existing declaration-time overlap, lexical priority, immediate
multiple-head conflict and candidate discovery policies remain. Guard
conjunction exclusion, complete authority of Missing producers, and
inference/static/other consumer audits remain open. Debug only, sccache
and Rust flags retained; no staging, commit or release build.

The two stable-project-identity failures and attribute import-coverage
failure reproduce on the freshly built integration executable; no
causal attribution or fix is claimed.

### Executed unit witnesses
- `checker::binding::binding_control_tests::binding_relation_cannot_publish_unresolved_refutation_as_mismatch` — pass
- `checker::binding::binding_control_tests::reconcile_binding_contract_with_control_preserves_cancelled_and_budget` — pass
- `checker::context::tests::expression_owner_stack_unwinds_in_all_build_profiles` — pass
- `checker::context::tests::dispatch_target_preserves_callable_identity` — pass
- `checker::context::tests::finalization_resource_sidecar_reports_actual_return_check_terminal` — pass
- `checker::context::tests::finalized_body_observations_include_return_contract_relation_reads` — pass
- `checker::context::tests::late_blocked_relation_revokes_committed_tuple_construction` — pass
- `checker::context::tests::flow_invariant_is_recorded_before_callable_containment` — pass
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes` — pass
- `checker::context::tests::native_availability_receipts_are_module_and_static_definition_scoped` — pass
- `checker::context::tests::present_internal_surface_route_does_not_require_callable_signature` — pass
- `checker::context::tests::published_annotation_diagnostics_join_all_error_causes` — pass
- `checker::context::tests::relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority` — pass
- `checker::context::tests::relation_authority_generations_isolate_shared_control_contexts_and_attachments` — pass
- `checker::context::tests::relation_cache_replays_exact_observations_and_leaves_uncaptured_subjects_uncaptured` — pass
- `checker::context::tests::relation_observation_conflict_rejects_cold_and_cached_evidence_without_overwriting` — pass
- `checker::context::tests::relation_observation_merge_is_atomic_on_conflicting_batch` — pass
- `checker::context::tests::native_signature_cache_restores_binders_and_isolates_incomplete_authority` — pass
- `checker::context::tests::synthesize_method_call_emits_hint_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_method_call_resolves_exact_module_function_route` — pass
- `checker::context::tests::synthesize_set_property_rejects_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_setter_routes_and_selective_setter_only_import` — pass
- `checker::context::tests::synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity` — pass
- `checker::context::tests::tracking_resolver_demands_only_a_known_deferred_static_definition` — pass
- `checker::context::tests::tracking_resolver_demands_the_exact_unready_type_member_owner` — pass
- `checker::context::tests::tracking_resolver_records_exact_missing_public_route_dependency` — pass
- `checker::context::tests::tracking_resolver_records_imported_capability_and_route_dependencies` — pass
- `checker::context::tests::unsupported_call_publishes_bottom_intrinsic_and_stops_flow` — pass
- `generic_evidence::refinement_tests::assumed_trait_default_self_matches_its_canonical_store_form_only` — pass
- `generic_evidence::refinement_tests::branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_minimize_branch_edges_before_path_length` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_prefer_lexical_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_reject_missing_and_negative_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_one_fact_and_ignore_unrelated_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_two_fact_path_deterministically` — pass
- `generic_evidence::refinement_tests::candidate_selection_requires_definitive_exclusion_and_preserves_terminals` — pass
- `generic_evidence::refinement_tests::evidence_layout_follows_constraint_sequence_across_type_store_relocation` — pass
- `generic_evidence::refinement_tests::lexical_equality_is_congruent_through_applied_type_arguments` — pass
- `generic_evidence::refinement_tests::lexical_subtype_assumption_is_directional_and_respects_equivalence` — pass
- `generic_evidence::refinement_tests::nested_proof_subtype_obligation_cannot_reset_enclosing_pair_budget` — pass
- `generic_evidence::refinement_tests::noncanonical_subtype_obligation_and_legacy_failure_remain_blocked` — pass
- `generic_evidence::refinement_tests::proof_obligation_identity_shortcuts_respect_inherited_depth_and_cancellation` — pass
- `generic_evidence::refinement_tests::refine_type_is_independent_of_equality_direction_and_order` — pass
- `generic_evidence::refinement_tests::refine_type_keeps_parameter_cycles_symbolic_and_owner_facts_isolated` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_cancellation_and_budget_exhaustion` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_unresolved_projection_outcome` — pass
- `generic_evidence::refinement_tests::refine_type_reports_recursive_component_without_inventing_a_type` — pass
- `generic_evidence::refinement_tests::refine_type_transitive_projection_matches_parameter_under_assumed_conformance` — pass
- `impls::completeness_tests::completeness_maps_each_non_proven_state_without_collapsing_it` — pass
- `checker::context::tests::scoped_native_dispatch_rebuilds_for_distinct_store_forks` — pass
- `impls::completeness_tests::directional_value_binder_is_rigid_and_candidate_failure_is_atomic` — pass
- `impls::completeness_tests::enum_root_native_anchor_is_concrete_behavior_not_requirement` — pass
- `impls::completeness_tests::inherent_native_anchor_reaches_source_signature_validation` — pass
- `impls::completeness_tests::inherent_sum_root_matches_applied_case_without_erasing_variant_heads` — pass
- `impls::completeness_tests::terminal_state_retains_the_stronger_query_outcome` — pass
- `routes::relation_authority_tests::route_product_order_does_not_hide_later_refutation` — pass
- `routes::relation_authority_tests::route_subtype_requires_definitive_negative_authority` — pass
- `types::fits::tests::application_rejects_wrong_kind_and_wrong_value_and_types_the_result` — pass
- `types::fits::tests::const_int_fits_int_through_the_legacy_bridge` — pass
- `types::fits::tests::controlled_classifier_compounds_do_not_mask_operational_failure` — pass
- `types::fits::tests::controlled_telescope_retains_pair_allowance_and_cumulative_steps` — pass
- `types::fits::tests::controlled_value_fit_preserves_nested_relation_budget_and_depth` — pass
- `types::fits::tests::static_value_fits_intersection_conjunctively` — pass
- `types::fits::tests::type_kind_term_fits_type_classifier_and_rejects_value_classifier` — pass
- `types::relation::family_variance_tests::bound_family_covariance_uses_selector_keyed_fragment_subtyping` — pass
- `types::relation::family_variance_tests::declared_rest_family_restriction_retains_only_authenticated_domains` — pass
- `types::relation::family_variance_tests::exact_family_restriction_certifies_only_visible_required_scope` — pass
- `types::relation::family_variance_tests::exact_method_parameters_remain_invariant` — pass
- `types::relation::family_variance_tests::family_covariance_respects_closed_surface_exactness` — pass
- `types::relation::family_variance_tests::family_restriction_coverage_ignores_optional_requested_entries` — pass
- `types::relation::family_variance_tests::unbound_family_receiver_and_fragment_variance_are_independent` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::existential_pack_charges_caller_and_preserves_depth_on_cache_hits` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::legacy_refutations_are_not_negative_authority` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::record_conjunction_preserves_later_definitive_mismatch_after_blocked_field` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass
- `types::relation::tests::unavailable_existential_authority_is_not_a_definitive_refutation` — pass
- `impls::completeness_tests::conformance_index_differential_and_scaling_parity` — pass

### Executed integration witnesses
- `semantic::capabilities::authority::assumed_body_yields_satisfied_assumed_validation` — pass
- `semantic::capabilities::authority::established_body_certifies_declared_public_return_without_narrowing_api` — pass
- `semantic::capabilities::authority::invalid_tail_recovery_knowledge_is_not_published_as_proven_return` — pass
- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — pass
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — pass
- `semantic::capabilities::derived_conformance::assumed_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_conformance` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_equality` — pass
- `semantic::capabilities::derived_conformance::budget_and_cancellation_preserved_in_rule_proof` — pass
- `semantic::capabilities::derived_conformance::conditional_iterator_feeds_derived_iterable` — pass
- `semantic::capabilities::derived_conformance::derived_associated_item_normalizes_through_antecedent_evidence` — pass
- `semantic::capabilities::derived_conformance::derived_associated_iterator_is_exact_subject` — pass
- `semantic::capabilities::derived_conformance::derived_equality_solver_consumes_rule_binding` — pass
- `semantic::capabilities::derived_conformance::derived_iterator_rule_satisfies_iterable_contract_using_memoized_iterator_proof` — pass
- `semantic::capabilities::derived_conformance::derived_projection_guards_share_budget_and_absolute_depth` — pass
- `semantic::capabilities::derived_conformance::derived_projection_normalizes_inside_nested_type` — pass
- `semantic::capabilities::derived_conformance::derived_rule_failed_has_no_partial_evidence` — pass
- `semantic::capabilities::derived_conformance::dynamic_does_not_satisfy_trait_contract` — pass
- `semantic::capabilities::derived_conformance::exact_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::exact_trait_header_proof_publishes_associated_normalized_target_and_trait_arguments` — pass
- `semantic::capabilities::derived_conformance::exact_value_classifier_proof_preserves_operational_outcomes` — pass
- `semantic::capabilities::derived_conformance::exact_witness_normalization_consumes_proof_control` — pass
- `semantic::capabilities::derived_conformance::exact_witness_requires_exclusion_of_unresolved_derived_competitor` — pass
- `semantic::capabilities::derived_conformance::explicit_and_derived_exact_relation_conflict` — pass
- `semantic::capabilities::derived_conformance::explicit_trait_contract_validates_successfully` — pass
- `semantic::capabilities::derived_conformance::generic_derived_associated_projection_remains_symbolic` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_associated_binding_uses_trait_owned_requirement` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_constraint_order_is_fingerprint_stable` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_order_does_not_select_winner` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_parameter_renaming_is_semantically_equal` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_witness_does_not_enter_inherent_surface` — pass
- `semantic::capabilities::derived_conformance::guarded_generic_target_conformance_forms_rule` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_requires_consequent_trait_ownership` — pass
- `semantic::capabilities::derived_conformance::inherited_exact_witness_resolution_cannot_reset_depth_or_steps` — pass
- `semantic::capabilities::derived_conformance::mutual_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::nested_derived_chain_works` — pass
- `semantic::capabilities::derived_conformance::non_iterator_does_not_derive_iterable` — pass
- `semantic::capabilities::derived_conformance::overlapping_generic_target_rules_are_rejected` — pass
- `semantic::capabilities::derived_conformance::self_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::trait_contract_does_not_require_associated_declaration_bound_syntax` — pass
- `semantic::capabilities::derived_conformance::trait_contract_constraint_order_is_canonical` — pass
- `semantic::capabilities::derived_conformance::trait_contract_qualified_nested_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_recursive_implication_terminates_without_success` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_associated_item_mismatch` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_nonconforming_associated_iterator` — pass
- `semantic::capabilities::derived_conformance::trait_contract_unknown_own_associated_projection_diagnoses` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_associated_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_forms` — pass
- `semantic::capabilities::derived_conformance::unguarded_generic_target_conformance_is_rejected` — pass
- `semantic::capabilities::existential::any_trait_alias_forms_an_existential_type` — pass
- `semantic::capabilities::existential::associated_type_binding_in_existential_is_diagnosed` — pass
- `semantic::capabilities::existential::child_existential_widens_to_parent_existential` — pass
- `semantic::capabilities::existential::conforming_class_packs_into_existential_of_its_trait_and_supertrait` — pass
- `semantic::capabilities::existential::dispatchability_accepts_instance_only_traits_and_names_each_rejection` — pass
- `semantic::capabilities::existential::existential_does_not_expose_members_of_unrelated_traits` — pass
- `semantic::capabilities::existential::existential_identity_is_exact_trait_reference` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_trait_members` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_where_surfaces_are_visible` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_callable_and_field_signatures` — pass
- `semantic::capabilities::existential::generic_parameter_bounded_by_trait_packs_in_every_assignability_position` — pass
- `semantic::capabilities::existential::identical_existential_flow_records_no_coercion` — pass
- `semantic::capabilities::existential::multi_application_parent_is_ambiguous_through_an_existential` — pass
- `semantic::capabilities::existential::generic_pack_refreshes_when_generic_bound_changes` — pass
- `semantic::capabilities::existential::non_conforming_class_does_not_pack` — pass
- `semantic::capabilities::existential::pack_and_upcast_sites_are_recorded_in_every_assignability_position` — pass
- `semantic::capabilities::existential::parent_existential_does_not_narrow_to_child_existential` — pass
- `semantic::capabilities::existential::self_in_result_position_erases_to_the_existential` — pass
- `semantic::capabilities::existential::send_through_existential_selects_own_and_inherited_requirements` — pass
- `semantic::capabilities::existential::pack_dependency_refreshes_when_the_conformance_changes` — pass
- `semantic::capabilities::existential::type_test_against_existential_is_static_when_decided_and_diagnosed_otherwise` — pass
- `semantic::capabilities::existential::unconstrained_generic_parameter_records_no_pack_coercion` — pass
- `semantic::capabilities::existential::signature_formation_diagnostic_follows_edits_to_the_named_trait` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::existential::union_pack_records_one_coercion_and_follows_each_member_conformance` — pass
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::capabilities::route_oracle_differential::route_checker_agrees_with_region_oracle` — pass
- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::capabilities::traits::distinct_literal_trait_arguments_select_distinct_coherent_heads` — pass
- `semantic::capabilities::traits::exact_projection_integration_normalizes_parameter_and_return_witness_contracts` — pass
- `semantic::capabilities::traits::exact_projection_normalization_consumes_published_associated_evidence` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_ambiguity` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_exact_enum_case_identity` — pass
- `semantic::capabilities::traits::generic_trait_associated_projection_retains_abstract_trait_arguments` — pass
- `semantic::capabilities::traits::generic_trait_bounds_preserve_and_validate_literal_arguments` — pass
- `semantic::capabilities::traits::generic_trait_call_publishes_selected_witness_binders_and_checked_proofs` — pass
- `semantic::capabilities::traits::generic_trait_header_prerequisite_unblocks_qualified_projection_alias` — pass
- `semantic::capabilities::traits::generic_trait_witness_binding_transport_does_not_bypass_requirement_bounds` — pass
- `semantic::capabilities::traits::normalized_associated_projection_rejects_incompatible_witness` — pass
- `semantic::capabilities::traits::projection_normalization_propagates_cancellation_and_budget_states` — pass
- `semantic::capabilities::traits::projection_normalization_modes_preserve_symbolic_source_and_unknown_states` — pass
- `semantic::capabilities::traits::runtime_only_data_trait_classifier_is_rejected_before_evidence_publication` — pass
- `semantic::capabilities::traits::source_conformance_projection_normalizes_sibling_bindings_and_local_signatures` — pass
- `semantic::capabilities::traits::source_projection_normalization_detects_recursive_binding_cycles` — pass
- `semantic::capabilities::traits::source_conformance_projection_is_order_independent_and_cycles_are_incomplete` — pass
- `semantic::capabilities::traits::trait_associated_projection_same_spelling_is_trait_owned` — pass
- `semantic::capabilities::traits::trait_associated_projection_formation_is_source_order_independent_and_nested` — pass
- `semantic::capabilities::traits::trait_default_can_use_abstract_associated_projection_and_exact_view_normalizes_it` — pass
- `semantic::capabilities::traits::trait_literal_is_validated_against_its_value_classifier` — pass
- `semantic::capabilities::traits::trait_property_accepts_explicit_ordinary_getter_and_setter_witnesses` — pass
- `semantic::capabilities::typed_routes::bare_never_cannot_form_a_discriminating_route_slot` — pass
- `semantic::capabilities::typed_routes::never_has_no_executable_route_predicate` — pass
- `semantic::capabilities::typed_routes::never_union_nominal_uses_the_inhabited_nominal_region` — pass
- `semantic::capabilities::typed_routes::nominal_and_any_route_forms_without_universe_bootstrap` — pass
- `semantic::capabilities::typed_routes::shared_bare_never_is_also_rejected` — pass
- `semantic::dispatch::differential::candidate_permutations_preserve_canonical_domains_and_selection` — pass
- `semantic::dispatch::differential::duplicate_domain_rejection_agrees_with_independent_oracle` — pass
- `semantic::capabilities::traits::unknown_trait_associated_projection_reports_written_name` — pass
- `semantic::dispatch::differential::finite_diamond_selection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::missing_meet_rejection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::non_monotone_result_rejection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::static_union_coverage_agrees_with_finite_oracle` — pass
- `semantic::dispatch::differential::static_union_coverage_hole_agrees_with_finite_oracle` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::foundations::binding_contracts::eligible_no_evidence_receives_assumption_but_coverage_gap_does_not` — pass
- `semantic::foundations::binding_contracts::established_actual_is_retained_and_validated_against_contract` — pass
- `semantic::foundations::binding_contracts::no_contract_keeps_current_fact_unconstrained` — pass
- `semantic::foundations::binding_contracts::refuted_contract_does_not_replace_actual_knowledge` — pass
- `semantic::dispatch::differential::exhaustive_small_product_route_space_agrees_with_oracle` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::foundations::record_rows_field_keys::anonymous_record_key_domains_retain_distinct_canonical_row_and_type_identities` — pass
- `semantic::foundations::record_rows_field_keys::canonical_row_identity_is_order_independent_for_mixed_field_keys` — pass
- `semantic::foundations::record_rows_field_keys::canonical_row_rejects_exact_duplicates_for_every_field_key_kind` — pass
- `semantic::foundations::record_rows_field_keys::covering_materialization_recurses_through_row_projection_carriers` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_union_with_unresolved_parameter_does_not_claim_absence` — pass
- `semantic::foundations::record_rows_field_keys::lookup_unordered_field_distinguishes_fixed_tail_absent_and_unknown` — pass
- `semantic::foundations::record_rows_field_keys::self_specialization_recurses_through_all_record_row_carriers` — pass
- `semantic::foundations::record_rows_field_keys::self_specialization_recurses_through_generic_constraint_trait_arguments` — pass
- `semantic::foundations::record_rows_field_keys::solver_correspondence_handles_ten_thousand_field_prefixes` — pass
- `semantic::foundations::record_rows_field_keys::solver_lacks_preserve_exact_identity_for_all_field_key_kinds` — pass
- `semantic::foundations::record_rows_field_keys::solver_merges_mixed_canonical_prefixes_and_keeps_same_text_keys_distinct` — pass
- `semantic::foundations::record_rows_field_keys::subtype_checks_fixed_keys_and_row_tails_against_key_domains` — pass
- `semantic::foundations::record_rows_field_keys::subtype_optional_absence_uses_source_tail_key_membership` — pass
- `semantic::foundations::record_rows_field_keys::tail_key_and_value_domains_are_retained_and_must_be_proper_types` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::legacy_universe_core_path_is_not_a_dependency_sentinel` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head` — pass
- `semantic::incremental::db::base::callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing` — pass
- `semantic::incremental::db::base::reverse_invalidation_reaches_full_dependency_closure_deterministically` — pass
- `semantic::incremental::db::incremental::record_dependency_rejects_ready_but_unvalidated_dependency` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers` — pass
- `semantic::incremental::type_store_revisions::cancelled_update_preserves_last_known_good` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass
- `semantic::incremental::type_store_revisions::publication_effects_distinguish_initial_graph_build_from_body_edit` — pass
- `semantic::integration::phase_evidence::attribute_argument_roots_emit_exact_prelude_and_import_reads` — pass
- `semantic::integration::phase_evidence::attribute_argument_dynamic_trait_send_falls_back_to_runtime_imports` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass

### Separately rerun open failures
- `semantic::capabilities::traits::const_data_qualified_variant_source_form_matches_canonical_value_and_bounds` — reproduced
- `semantic::capabilities::traits::const_data_trait_argument_matches_the_same_value_in_a_generic_target` — reproduced
- `semantic::integration::phase_evidence::attribute_argument_selected_callable_emits_external_owner_requirement` — reproduced

277 selected executions passed; three additional known failures reproduced.

## REL-GAP-05 — inference projection and guard conjunctions

Baseline `50f88bba8` plus local worktree changes, 2026-12-15.
Production changes: `checker/inference.rs`, `generic_evidence.rs`.
Inference subtype projection normalizes legacy unresolved failures,
blocks dynamic obligations rather than manufacturing negative
subtyping, and preserves legacy blocked budget reports as typed
exhaustion. The existing solver outcome enum remains unchanged;
dynamic diagnostic text is not retained and the solve terminates on
blockage, not a new retry scheduler. The shared proof conjunction
returns ordered nested evidence only on complete success, continues
past unresolved conjuncts, stops at definitive exclusion or operational
interruption, and is used by conditional-source and guarded-rule
constraints and exact/normalized-derived trait-header obligations.
Header normalization ambiguity now blocks. Candidate classification
preserves legacy blocked exhaustion as a terminal.

| Gate | Result |
|---|---|
| Fresh debug library/integration build | Pass; 1m 10s |
| New witnesses | 2 unit and 1 integration passed |
| Expanded unit selection | 136 passed; 1.15s |
| Expanded integration selection | 135 passed, 40 failed; 110.26s |
| Strict private-item Rustdoc | Pass; 3m 11s including shared Cargo lock, no warnings |
| Architecture links, whitespace and targeted diff | Pass |

Every one of the 40 integration failure reports contains
`native.signature_mismatch: Transformation::lowered(using)`
(source anchor does not match the unique required owner/side/selector
ABI boundary). The failure was independently reproduced in
`guarded_generic_target_conformance_forms_rule`. Concurrent changes
to Universe callable/dispatch.telos and telos-native-surface generated
records introduce this boundary; they were not edited by this tranche.
A matched build on a corrected native surface is needed before broader
qualification can close. No claim that every failing test would pass
without this diagnostic; no pre-change executable comparison. The three
previously open attribute/static-project failures were not rerun here.
No assertion weakened. Debug only; configured sccache and Rust flags
retained, no stage/commit. Projection normalization guard selection,
complete negative-discovery authority and static predicate audit remain
open.

### Executed unit witnesses
- `checker::binding::binding_control_tests::binding_relation_cannot_publish_unresolved_refutation_as_mismatch` — pass
- `checker::binding::binding_control_tests::reconcile_binding_contract_with_control_preserves_cancelled_and_budget` — pass
- `checker::context::tests::expression_owner_stack_unwinds_in_all_build_profiles` — pass
- `checker::context::tests::dispatch_target_preserves_callable_identity` — pass
- `checker::context::tests::finalization_resource_sidecar_reports_actual_return_check_terminal` — pass
- `checker::context::tests::finalized_body_observations_include_return_contract_relation_reads` — pass
- `checker::context::tests::flow_invariant_is_recorded_before_callable_containment` — pass
- `checker::context::tests::late_blocked_relation_revokes_committed_tuple_construction` — pass
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes` — pass
- `checker::context::tests::native_availability_receipts_are_module_and_static_definition_scoped` — pass
- `checker::context::tests::present_internal_surface_route_does_not_require_callable_signature` — pass
- `checker::context::tests::published_annotation_diagnostics_join_all_error_causes` — pass
- `checker::context::tests::relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority` — pass
- `checker::context::tests::relation_authority_generations_isolate_shared_control_contexts_and_attachments` — pass
- `checker::context::tests::relation_cache_replays_exact_observations_and_leaves_uncaptured_subjects_uncaptured` — pass
- `checker::context::tests::relation_observation_conflict_rejects_cold_and_cached_evidence_without_overwriting` — pass
- `checker::context::tests::relation_observation_merge_is_atomic_on_conflicting_batch` — pass
- `checker::context::tests::native_signature_cache_restores_binders_and_isolates_incomplete_authority` — pass
- `checker::context::tests::synthesize_method_call_emits_hint_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_method_call_resolves_exact_module_function_route` — pass
- `checker::context::tests::synthesize_set_property_rejects_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_setter_routes_and_selective_setter_only_import` — pass
- `checker::context::tests::synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity` — pass
- `checker::context::tests::tracking_resolver_demands_only_a_known_deferred_static_definition` — pass
- `checker::context::tests::tracking_resolver_demands_the_exact_unready_type_member_owner` — pass
- `checker::context::tests::tracking_resolver_records_exact_missing_public_route_dependency` — pass
- `checker::context::tests::tracking_resolver_records_imported_capability_and_route_dependencies` — pass
- `checker::context::tests::unsupported_call_publishes_bottom_intrinsic_and_stops_flow` — pass
- `checker::inference::tests::callable_subtype_is_contravariant_in_parameters_and_covariant_in_return` — pass
- `checker::inference::tests::compound_subtype_matches_canonical_variance_directions` — pass
- `checker::inference::tests::compound_subtype_uses_declared_variance` — pass
- `checker::inference::tests::constructor_position_selection_handles_adversarial_width_without_enumeration` — pass
- `checker::context::tests::scoped_native_dispatch_rebuilds_for_distinct_store_forks` — pass
- `checker::inference::tests::edge_worklist_cancellation_and_budget_parity` — pass
- `checker::inference::tests::edge_worklist_disconnected_components_do_not_revisit_unrelated_edges` — pass
- `checker::inference::tests::edge_worklist_quiescence_oracle_and_differential_parity` — pass
- `checker::inference::tests::expected_term_rewrites_solved_nested_variables` — pass
- `checker::inference::tests::flexible_terms_can_defer_rigid_equality_without_solving_the_rigid` — pass
- `checker::inference::tests::higher_kinded_application_binds_constructor_and_argument` — pass
- `checker::inference::tests::inference_intersection_preserves_structure_and_materializes_back` — pass
- `checker::inference::tests::inference_relation_projection_requires_definitive_negative_evidence` — pass
- `checker::inference::tests::invalid_application_is_not_reported_as_underconstraint` — pass
- `checker::inference::tests::missing_variable_metadata_is_an_internal_failure` — pass
- `checker::inference::tests::nested_frames_share_allocator_without_reusing_variables` — pass
- `checker::inference::tests::normalization_rewrite_counts_as_progress_before_residual_retry` — pass
- `checker::inference::tests::normalized_projection_conflict_is_adjudicated_on_canonical_retry` — pass
- `checker::inference::tests::open_tuple_lanes_survive_solver_capture_and_reassembly` — pass
- `checker::inference::tests::repeated_deferred_unification_is_idempotent` — pass
- `checker::inference::tests::rigid_parameter_unification_against_structural_term_terminates` — pass
- `checker::inference::tests::rigid_terms_are_identity_equal_but_never_assignment_targets` — pass
- `checker::inference::tests::static_data_constructor_unification_refutes_domain_and_constructor_mismatch` — pass
- `checker::inference::tests::static_data_constructor_unification_solves_const_int_payload` — pass
- `generic_evidence::refinement_tests::assumed_trait_default_self_matches_its_canonical_store_form_only` — pass
- `generic_evidence::refinement_tests::branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_minimize_branch_edges_before_path_length` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_prefer_lexical_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_reject_missing_and_negative_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_one_fact_and_ignore_unrelated_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_two_fact_path_deterministically` — pass
- `generic_evidence::refinement_tests::candidate_selection_requires_definitive_exclusion_and_preserves_terminals` — pass
- `generic_evidence::refinement_tests::constraint_conjunction_preserves_decisive_failure_and_operational_stops` — pass
- `generic_evidence::refinement_tests::evidence_layout_follows_constraint_sequence_across_type_store_relocation` — pass
- `generic_evidence::refinement_tests::lexical_equality_is_congruent_through_applied_type_arguments` — pass
- `generic_evidence::refinement_tests::lexical_subtype_assumption_is_directional_and_respects_equivalence` — pass
- `generic_evidence::refinement_tests::nested_proof_subtype_obligation_cannot_reset_enclosing_pair_budget` — pass
- `generic_evidence::refinement_tests::noncanonical_subtype_obligation_and_legacy_failure_remain_blocked` — pass
- `generic_evidence::refinement_tests::proof_obligation_identity_shortcuts_respect_inherited_depth_and_cancellation` — pass
- `generic_evidence::refinement_tests::refine_type_is_independent_of_equality_direction_and_order` — pass
- `generic_evidence::refinement_tests::refine_type_keeps_parameter_cycles_symbolic_and_owner_facts_isolated` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_cancellation_and_budget_exhaustion` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_unresolved_projection_outcome` — pass
- `generic_evidence::refinement_tests::refine_type_reports_recursive_component_without_inventing_a_type` — pass
- `generic_evidence::refinement_tests::refine_type_transitive_projection_matches_parameter_under_assumed_conformance` — pass
- `impls::completeness_tests::completeness_maps_each_non_proven_state_without_collapsing_it` — pass
- `checker::inference::tests::constructor_position_selection_matches_exhaustive_reference_for_small_inputs` — pass
- `impls::completeness_tests::directional_value_binder_is_rigid_and_candidate_failure_is_atomic` — pass
- `impls::completeness_tests::enum_root_native_anchor_is_concrete_behavior_not_requirement` — pass
- `impls::completeness_tests::inherent_native_anchor_reaches_source_signature_validation` — pass
- `impls::completeness_tests::inherent_sum_root_matches_applied_case_without_erasing_variant_heads` — pass
- `impls::completeness_tests::terminal_state_retains_the_stronger_query_outcome` — pass
- `routes::relation_authority_tests::route_product_order_does_not_hide_later_refutation` — pass
- `routes::relation_authority_tests::route_subtype_requires_definitive_negative_authority` — pass
- `types::fits::tests::application_rejects_wrong_kind_and_wrong_value_and_types_the_result` — pass
- `types::fits::tests::const_int_fits_int_through_the_legacy_bridge` — pass
- `types::fits::tests::controlled_classifier_compounds_do_not_mask_operational_failure` — pass
- `types::fits::tests::controlled_telescope_retains_pair_allowance_and_cumulative_steps` — pass
- `types::fits::tests::controlled_value_fit_preserves_nested_relation_budget_and_depth` — pass
- `types::fits::tests::static_value_fits_intersection_conjunctively` — pass
- `types::fits::tests::type_kind_term_fits_type_classifier_and_rejects_value_classifier` — pass
- `types::relation::family_variance_tests::bound_family_covariance_uses_selector_keyed_fragment_subtyping` — pass
- `types::relation::family_variance_tests::declared_rest_family_restriction_retains_only_authenticated_domains` — pass
- `types::relation::family_variance_tests::exact_family_restriction_certifies_only_visible_required_scope` — pass
- `types::relation::family_variance_tests::exact_method_parameters_remain_invariant` — pass
- `types::relation::family_variance_tests::family_covariance_respects_closed_surface_exactness` — pass
- `types::relation::family_variance_tests::family_restriction_coverage_ignores_optional_requested_entries` — pass
- `types::relation::family_variance_tests::unbound_family_receiver_and_fragment_variance_are_independent` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `impls::completeness_tests::conformance_index_differential_and_scaling_parity` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::existential_pack_charges_caller_and_preserves_depth_on_cache_hits` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::legacy_refutations_are_not_negative_authority` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::record_conjunction_preserves_later_definitive_mismatch_after_blocked_field` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass
- `types::relation::tests::unavailable_existential_authority_is_not_a_definitive_refutation` — pass

### Executed integration witnesses
- `semantic::capabilities::authority::assumed_body_yields_satisfied_assumed_validation` — pass
- `semantic::capabilities::authority::established_body_certifies_declared_public_return_without_narrowing_api` — pass
- `semantic::capabilities::authority::invalid_tail_recovery_knowledge_is_not_published_as_proven_return` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_conformance` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_equality` — pass
- `semantic::capabilities::derived_conformance::budget_and_cancellation_preserved_in_rule_proof` — pass
- `semantic::capabilities::derived_conformance::definitive_guard_failure_excludes_candidate_after_recursive_guard` — pass
- `semantic::capabilities::derived_conformance::derived_rule_failed_has_no_partial_evidence` — pass
- `semantic::capabilities::derived_conformance::dynamic_does_not_satisfy_trait_contract` — pass
- `semantic::capabilities::derived_conformance::exact_trait_header_proof_publishes_associated_normalized_target_and_trait_arguments` — pass
- `semantic::capabilities::derived_conformance::exact_witness_requires_exclusion_of_unresolved_derived_competitor` — pass
- `semantic::capabilities::derived_conformance::explicit_and_derived_exact_relation_conflict` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_associated_binding_uses_trait_owned_requirement` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_order_does_not_select_winner` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_constraint_order_is_fingerprint_stable` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_parameter_renaming_is_semantically_equal` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_witness_does_not_enter_inherent_surface` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_requires_consequent_trait_ownership` — pass
- `semantic::capabilities::derived_conformance::mutual_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::overlapping_generic_target_rules_are_rejected` — pass
- `semantic::capabilities::derived_conformance::self_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::trait_contract_constraint_order_is_canonical` — pass
- `semantic::capabilities::derived_conformance::trait_contract_qualified_nested_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_recursive_implication_terminates_without_success` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_associated_item_mismatch` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_nonconforming_associated_iterator` — pass
- `semantic::capabilities::derived_conformance::trait_contract_unknown_own_associated_projection_diagnoses` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_associated_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_forms` — pass
- `semantic::capabilities::derived_conformance::unguarded_generic_target_conformance_is_rejected` — pass
- `semantic::capabilities::existential::associated_type_binding_in_existential_is_diagnosed` — pass
- `semantic::capabilities::existential::dispatchability_accepts_instance_only_traits_and_names_each_rejection` — pass
- `semantic::capabilities::existential::existential_does_not_expose_members_of_unrelated_traits` — pass
- `semantic::capabilities::existential::existential_identity_is_exact_trait_reference` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_trait_members` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_where_surfaces_are_visible` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_callable_and_field_signatures` — pass
- `semantic::capabilities::existential::multi_application_parent_is_ambiguous_through_an_existential` — pass
- `semantic::capabilities::existential::generic_pack_refreshes_when_generic_bound_changes` — pass
- `semantic::capabilities::existential::non_conforming_class_does_not_pack` — pass
- `semantic::capabilities::existential::parent_existential_does_not_narrow_to_child_existential` — pass
- `semantic::capabilities::existential::pack_dependency_refreshes_when_the_conformance_changes` — pass
- `semantic::capabilities::existential::type_test_against_existential_is_static_when_decided_and_diagnosed_otherwise` — pass
- `semantic::capabilities::existential::unconstrained_generic_parameter_records_no_pack_coercion` — pass
- `semantic::capabilities::existential::signature_formation_diagnostic_follows_edits_to_the_named_trait` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::capabilities::route_oracle_differential::route_checker_agrees_with_region_oracle` — pass
- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::capabilities::traits::exact_projection_integration_normalizes_parameter_and_return_witness_contracts` — pass
- `semantic::capabilities::traits::exact_projection_normalization_consumes_published_associated_evidence` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_ambiguity` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_exact_enum_case_identity` — pass
- `semantic::capabilities::traits::generic_trait_bounds_preserve_and_validate_literal_arguments` — pass
- `semantic::capabilities::traits::generic_trait_header_prerequisite_unblocks_qualified_projection_alias` — pass
- `semantic::capabilities::traits::generic_trait_witness_binding_transport_does_not_bypass_requirement_bounds` — pass
- `semantic::capabilities::traits::projection_normalization_modes_preserve_symbolic_source_and_unknown_states` — pass
- `semantic::capabilities::traits::projection_normalization_propagates_cancellation_and_budget_states` — pass
- `semantic::capabilities::traits::normalized_associated_projection_rejects_incompatible_witness` — pass
- `semantic::capabilities::traits::runtime_only_data_trait_classifier_is_rejected_before_evidence_publication` — pass
- `semantic::capabilities::traits::source_conformance_projection_normalizes_sibling_bindings_and_local_signatures` — pass
- `semantic::capabilities::traits::source_projection_normalization_detects_recursive_binding_cycles` — pass
- `semantic::capabilities::traits::source_conformance_projection_is_order_independent_and_cycles_are_incomplete` — pass
- `semantic::capabilities::traits::trait_literal_is_validated_against_its_value_classifier` — pass
- `semantic::capabilities::typed_routes::bare_never_cannot_form_a_discriminating_route_slot` — pass
- `semantic::capabilities::typed_routes::never_has_no_executable_route_predicate` — pass
- `semantic::capabilities::typed_routes::never_union_nominal_uses_the_inhabited_nominal_region` — pass
- `semantic::capabilities::typed_routes::nominal_and_any_route_forms_without_universe_bootstrap` — pass
- `semantic::capabilities::typed_routes::shared_bare_never_is_also_rejected` — pass
- `semantic::dispatch::differential::candidate_permutations_preserve_canonical_domains_and_selection` — pass
- `semantic::dispatch::differential::duplicate_domain_rejection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::exhaustive_small_product_route_space_agrees_with_oracle` — pass
- `semantic::dispatch::differential::finite_diamond_selection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::missing_meet_rejection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::non_monotone_result_rejection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::static_union_coverage_agrees_with_finite_oracle` — pass
- `semantic::dispatch::differential::static_union_coverage_hole_agrees_with_finite_oracle` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::foundations::binding_contracts::eligible_no_evidence_receives_assumption_but_coverage_gap_does_not` — pass
- `semantic::foundations::binding_contracts::established_actual_is_retained_and_validated_against_contract` — pass
- `semantic::foundations::binding_contracts::no_contract_keeps_current_fact_unconstrained` — pass
- `semantic::foundations::binding_contracts::refuted_contract_does_not_replace_actual_knowledge` — pass
- `semantic::capabilities::traits::unknown_trait_associated_projection_reports_written_name` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::foundations::generic_inference_proof_integrity::dependent_generic_conflict_does_not_publish_partial_specialization` — pass
- `semantic::foundations::generic_inference_proof_integrity::dynamic_generic_premise_produces_dynamic_dependent_result` — pass
- `semantic::foundations::generic_inference_proof_integrity::dynamic_non_return_generic_premise_keeps_fixed_return_known` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::foundations::generic_inference_proof_integrity::generic_argument_conflict_targets_failing_argument_range` — pass
- `semantic::foundations::generic_inference_proof_integrity::generic_known_argument_still_publishes_established_result` — pass
- `semantic::foundations::generic_inference_proof_integrity::unresolved_generic_premise_blocks_call_without_erasing_fixed_return` — pass
- `semantic::foundations::generic_inference_proof_integrity::unresolved_required_generic_premise_prevents_known_dependent_result` — pass
- `semantic::foundations::record_rows_field_keys::anonymous_record_key_domains_retain_distinct_canonical_row_and_type_identities` — pass
- `semantic::foundations::record_rows_field_keys::canonical_row_identity_is_order_independent_for_mixed_field_keys` — pass
- `semantic::foundations::record_rows_field_keys::canonical_row_rejects_exact_duplicates_for_every_field_key_kind` — pass
- `semantic::foundations::record_rows_field_keys::covering_materialization_recurses_through_row_projection_carriers` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_union_with_unresolved_parameter_does_not_claim_absence` — pass
- `semantic::foundations::record_rows_field_keys::lookup_unordered_field_distinguishes_fixed_tail_absent_and_unknown` — pass
- `semantic::foundations::record_rows_field_keys::self_specialization_recurses_through_all_record_row_carriers` — pass
- `semantic::foundations::record_rows_field_keys::self_specialization_recurses_through_generic_constraint_trait_arguments` — pass
- `semantic::foundations::record_rows_field_keys::solver_correspondence_handles_ten_thousand_field_prefixes` — pass
- `semantic::foundations::record_rows_field_keys::solver_lacks_preserve_exact_identity_for_all_field_key_kinds` — pass
- `semantic::foundations::record_rows_field_keys::solver_merges_mixed_canonical_prefixes_and_keeps_same_text_keys_distinct` — pass
- `semantic::foundations::record_rows_field_keys::subtype_checks_fixed_keys_and_row_tails_against_key_domains` — pass
- `semantic::foundations::record_rows_field_keys::subtype_optional_absence_uses_source_tail_key_membership` — pass
- `semantic::foundations::record_rows_field_keys::tail_key_and_value_domains_are_retained_and_must_be_proper_types` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::legacy_universe_core_path_is_not_a_dependency_sentinel` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::foundations::generic_inference_proof_integrity::labeled_generic_conflicts_keep_the_failing_argument_range_at_each_position` — pass
- `semantic::incremental::db::base::callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing` — pass
- `semantic::incremental::db::base::reverse_invalidation_reaches_full_dependency_closure_deterministically` — pass
- `semantic::incremental::db::incremental::record_dependency_rejects_ready_but_unvalidated_dependency` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::incremental::type_store_revisions::cancelled_update_preserves_last_known_good` — pass
- `semantic::incremental::type_store_revisions::publication_effects_distinguish_initial_graph_build_from_body_edit` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass
- `semantic::integration::phase_evidence::attribute_argument_roots_emit_exact_prelude_and_import_reads` — pass
- `semantic::integration::phase_evidence::attribute_argument_dynamic_trait_send_falls_back_to_runtime_imports` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass

### Integration failures with shared native ABI diagnostic
- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — failed
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — failed
- `semantic::capabilities::derived_conformance::assumed_iterator_derives_iterable` — failed
- `semantic::capabilities::derived_conformance::conditional_iterator_feeds_derived_iterable` — failed
- `semantic::capabilities::derived_conformance::derived_associated_item_normalizes_through_antecedent_evidence` — failed
- `semantic::capabilities::derived_conformance::derived_associated_iterator_is_exact_subject` — failed
- `semantic::capabilities::derived_conformance::derived_equality_solver_consumes_rule_binding` — failed
- `semantic::capabilities::derived_conformance::derived_iterator_rule_satisfies_iterable_contract_using_memoized_iterator_proof` — failed
- `semantic::capabilities::derived_conformance::derived_projection_guards_share_budget_and_absolute_depth` — failed
- `semantic::capabilities::derived_conformance::derived_projection_normalizes_inside_nested_type` — failed
- `semantic::capabilities::derived_conformance::exact_iterator_derives_iterable` — failed
- `semantic::capabilities::derived_conformance::exact_value_classifier_proof_preserves_operational_outcomes` — failed
- `semantic::capabilities::derived_conformance::exact_witness_normalization_consumes_proof_control` — failed
- `semantic::capabilities::derived_conformance::explicit_trait_contract_validates_successfully` — failed
- `semantic::capabilities::derived_conformance::generic_derived_associated_projection_remains_symbolic` — failed
- `semantic::capabilities::derived_conformance::guarded_generic_target_conformance_forms_rule` — failed
- `semantic::capabilities::derived_conformance::inherited_exact_witness_resolution_cannot_reset_depth_or_steps` — failed
- `semantic::capabilities::derived_conformance::nested_derived_chain_works` — failed
- `semantic::capabilities::derived_conformance::non_iterator_does_not_derive_iterable` — failed
- `semantic::capabilities::derived_conformance::trait_contract_does_not_require_associated_declaration_bound_syntax` — failed
- `semantic::capabilities::existential::any_trait_alias_forms_an_existential_type` — failed
- `semantic::capabilities::existential::child_existential_widens_to_parent_existential` — failed
- `semantic::capabilities::existential::conforming_class_packs_into_existential_of_its_trait_and_supertrait` — failed
- `semantic::capabilities::existential::generic_parameter_bounded_by_trait_packs_in_every_assignability_position` — failed
- `semantic::capabilities::existential::identical_existential_flow_records_no_coercion` — failed
- `semantic::capabilities::existential::pack_and_upcast_sites_are_recorded_in_every_assignability_position` — failed
- `semantic::capabilities::existential::self_in_result_position_erases_to_the_existential` — failed
- `semantic::capabilities::existential::send_through_existential_selects_own_and_inherited_requirements` — failed
- `semantic::capabilities::existential::union_pack_records_one_coercion_and_follows_each_member_conformance` — failed
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — failed
- `semantic::capabilities::traits::distinct_literal_trait_arguments_select_distinct_coherent_heads` — failed
- `semantic::capabilities::traits::generic_trait_associated_projection_retains_abstract_trait_arguments` — failed
- `semantic::capabilities::traits::generic_trait_call_publishes_selected_witness_binders_and_checked_proofs` — failed
- `semantic::capabilities::traits::trait_associated_projection_same_spelling_is_trait_owned` — failed
- `semantic::capabilities::traits::trait_associated_projection_formation_is_source_order_independent_and_nested` — failed
- `semantic::capabilities::traits::trait_default_can_use_abstract_associated_projection_and_exact_view_normalizes_it` — failed
- `semantic::capabilities::traits::trait_property_accepts_explicit_ordinary_getter_and_setter_witnesses` — failed
- `semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head` — failed
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers` — failed
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — failed

271 selected executions passed; 40 failed. Broader qualification is blocked.

## REL-GAP-05 — associated-projection candidate authority

Baseline `50f88bba8` plus local worktree changes, 2026-12-15.
Production change: `types/projection.rs`. All three independent derived
first-success loops are replaced by the shared generic conformance
proof query for nonempty derived-rule buckets. The proof query inherits
normalization resource control and returns updated counters/peak depth.
Retained and newly selected evidence share subject/trait binding
extraction. Conflict IDs, incomplete evidence, dynamic obligations and
operational terminals survive selection. Existing lexical refinements,
staged binding and source formation paths retain priority; exact-only
lookup with empty/unavailable derived bucket is unchanged. Ambiguity
without a conflict ID list is projected to InferenceAmbiguous blockage.
Incomplete discovery authority, exact-only resolution, cross-engine
proof memo reuse and dependency observation remain separate audits.

| Gate | Result |
|---|---|
| Fresh debug library/integration build | Pass; 2m 42s including shared lock wait |
| New focused integration witness | Pass; 1.77s |
| Expanded unit selection | 137 passed; 1.24s |
| Expanded integration selection | 176 passed; 0 failed |
| Previous native ABI-blocked cases | All 40 passed on fresh executable |
| Strict private-item Rustdoc | Pass; 1m 14s including lock wait, no warnings |
| Separate recheck of older open failures | 3 reproduced; 5.99s |
| Architecture links, whitespace and targeted diff | Pass |

The new fixture uses source-published exact and derived rule evidence
and controlled local rule indexes. Both exact and generic modes admit
unique exact/derived bindings, block an unresolved recursive competitor,
and report ambiguity for two distinct admitted rule IDs with identical
bindings. The duplicate rule identity is a deliberate test-only index
injection, not a new source coherence policy. Existing symbolic derived
projection and resource/depth witnesses pass. The previous executable
still reproduced the native ABI diagnostic at the start; on the fresh
build all 40 previously affected cases passed. No concurrent native
implementation was edited and no causal fix by this slice is claimed.
The earlier attribute import coverage and two static-project-identity
failures were reproduced separately with their original signatures.
No assertions weakened, no full-suite or performance claim. Debug only;
configured sccache and Rust flags retained, no stage or commit.

### Executed unit witnesses
- `checker::binding::binding_control_tests::binding_relation_cannot_publish_unresolved_refutation_as_mismatch` — pass
- `checker::binding::binding_control_tests::reconcile_binding_contract_with_control_preserves_cancelled_and_budget` — pass
- `checker::context::tests::expression_owner_stack_unwinds_in_all_build_profiles` — pass
- `checker::context::tests::dispatch_target_preserves_callable_identity` — pass
- `checker::context::tests::finalization_resource_sidecar_reports_actual_return_check_terminal` — pass
- `checker::context::tests::finalized_body_observations_include_return_contract_relation_reads` — pass
- `checker::context::tests::flow_invariant_is_recorded_before_callable_containment` — pass
- `checker::context::tests::late_blocked_relation_revokes_committed_tuple_construction` — pass
- `checker::context::tests::missing_module_method_records_exact_method_and_getter_routes` — pass
- `checker::context::tests::native_availability_receipts_are_module_and_static_definition_scoped` — pass
- `checker::context::tests::present_internal_surface_route_does_not_require_callable_signature` — pass
- `checker::context::tests::published_annotation_diagnostics_join_all_error_causes` — pass
- `checker::context::tests::relation_assumption_tokens_require_exact_constraints_and_separate_bare_authority` — pass
- `checker::context::tests::relation_authority_generations_isolate_shared_control_contexts_and_attachments` — pass
- `checker::context::tests::relation_cache_replays_exact_observations_and_leaves_uncaptured_subjects_uncaptured` — pass
- `checker::context::tests::relation_observation_conflict_rejects_cold_and_cached_evidence_without_overwriting` — pass
- `checker::context::tests::relation_observation_merge_is_atomic_on_conflicting_batch` — pass
- `checker::context::tests::native_signature_cache_restores_binders_and_isolates_incomplete_authority` — pass
- `checker::context::tests::synthesize_method_call_emits_hint_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_method_call_resolves_exact_module_function_route` — pass
- `checker::context::tests::synthesize_set_property_rejects_when_only_getter_route_exists` — pass
- `checker::context::tests::synthesize_setter_routes_and_selective_setter_only_import` — pass
- `checker::context::tests::synthesize_unqualified_and_aliased_module_routes_preserve_canonical_callable_identity` — pass
- `checker::context::tests::tracking_resolver_demands_only_a_known_deferred_static_definition` — pass
- `checker::context::tests::tracking_resolver_demands_the_exact_unready_type_member_owner` — pass
- `checker::context::tests::tracking_resolver_records_exact_missing_public_route_dependency` — pass
- `checker::context::tests::tracking_resolver_records_imported_capability_and_route_dependencies` — pass
- `checker::context::tests::unsupported_call_publishes_bottom_intrinsic_and_stops_flow` — pass
- `checker::inference::tests::callable_subtype_is_contravariant_in_parameters_and_covariant_in_return` — pass
- `checker::inference::tests::compound_subtype_matches_canonical_variance_directions` — pass
- `checker::inference::tests::compound_subtype_uses_declared_variance` — pass
- `checker::inference::tests::constructor_position_selection_handles_adversarial_width_without_enumeration` — pass
- `checker::context::tests::scoped_native_dispatch_rebuilds_for_distinct_store_forks` — pass
- `checker::inference::tests::edge_worklist_cancellation_and_budget_parity` — pass
- `checker::inference::tests::edge_worklist_disconnected_components_do_not_revisit_unrelated_edges` — pass
- `checker::inference::tests::edge_worklist_quiescence_oracle_and_differential_parity` — pass
- `checker::inference::tests::expected_term_rewrites_solved_nested_variables` — pass
- `checker::inference::tests::flexible_terms_can_defer_rigid_equality_without_solving_the_rigid` — pass
- `checker::inference::tests::higher_kinded_application_binds_constructor_and_argument` — pass
- `checker::inference::tests::inference_intersection_preserves_structure_and_materializes_back` — pass
- `checker::inference::tests::inference_relation_projection_requires_definitive_negative_evidence` — pass
- `checker::inference::tests::invalid_application_is_not_reported_as_underconstraint` — pass
- `checker::inference::tests::missing_variable_metadata_is_an_internal_failure` — pass
- `checker::inference::tests::nested_frames_share_allocator_without_reusing_variables` — pass
- `checker::inference::tests::normalization_rewrite_counts_as_progress_before_residual_retry` — pass
- `checker::inference::tests::normalized_projection_conflict_is_adjudicated_on_canonical_retry` — pass
- `checker::inference::tests::open_tuple_lanes_survive_solver_capture_and_reassembly` — pass
- `checker::inference::tests::repeated_deferred_unification_is_idempotent` — pass
- `checker::inference::tests::rigid_parameter_unification_against_structural_term_terminates` — pass
- `checker::inference::tests::rigid_terms_are_identity_equal_but_never_assignment_targets` — pass
- `checker::inference::tests::static_data_constructor_unification_refutes_domain_and_constructor_mismatch` — pass
- `checker::inference::tests::static_data_constructor_unification_solves_const_int_payload` — pass
- `generic_evidence::refinement_tests::assumed_trait_default_self_matches_its_canonical_store_form_only` — pass
- `generic_evidence::refinement_tests::branch_assumptions_have_no_runtime_slots_and_ignore_negative_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_minimize_branch_edges_before_path_length` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_prefer_lexical_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_reject_missing_and_negative_paths` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_one_fact_and_ignore_unrelated_facts` — pass
- `generic_evidence::refinement_tests::branch_equivalence_dependencies_select_two_fact_path_deterministically` — pass
- `generic_evidence::refinement_tests::candidate_selection_requires_definitive_exclusion_and_preserves_terminals` — pass
- `generic_evidence::refinement_tests::constraint_conjunction_preserves_decisive_failure_and_operational_stops` — pass
- `generic_evidence::refinement_tests::evidence_layout_follows_constraint_sequence_across_type_store_relocation` — pass
- `generic_evidence::refinement_tests::lexical_equality_is_congruent_through_applied_type_arguments` — pass
- `generic_evidence::refinement_tests::lexical_subtype_assumption_is_directional_and_respects_equivalence` — pass
- `generic_evidence::refinement_tests::nested_proof_subtype_obligation_cannot_reset_enclosing_pair_budget` — pass
- `generic_evidence::refinement_tests::noncanonical_subtype_obligation_and_legacy_failure_remain_blocked` — pass
- `generic_evidence::refinement_tests::proof_obligation_identity_shortcuts_respect_inherited_depth_and_cancellation` — pass
- `generic_evidence::refinement_tests::refine_type_is_independent_of_equality_direction_and_order` — pass
- `generic_evidence::refinement_tests::refine_type_keeps_parameter_cycles_symbolic_and_owner_facts_isolated` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_cancellation_and_budget_exhaustion` — pass
- `generic_evidence::refinement_tests::refine_type_preserves_unresolved_projection_outcome` — pass
- `generic_evidence::refinement_tests::refine_type_reports_recursive_component_without_inventing_a_type` — pass
- `generic_evidence::refinement_tests::refine_type_transitive_projection_matches_parameter_under_assumed_conformance` — pass
- `impls::completeness_tests::completeness_maps_each_non_proven_state_without_collapsing_it` — pass
- `impls::completeness_tests::conformance_index_differential_and_scaling_parity` — pass
- `checker::inference::tests::constructor_position_selection_matches_exhaustive_reference_for_small_inputs` — pass
- `impls::completeness_tests::directional_value_binder_is_rigid_and_candidate_failure_is_atomic` — pass
- `impls::completeness_tests::enum_root_native_anchor_is_concrete_behavior_not_requirement` — pass
- `impls::completeness_tests::inherent_native_anchor_reaches_source_signature_validation` — pass
- `impls::completeness_tests::inherent_sum_root_matches_applied_case_without_erasing_variant_heads` — pass
- `impls::completeness_tests::terminal_state_retains_the_stronger_query_outcome` — pass
- `routes::relation_authority_tests::route_product_order_does_not_hide_later_refutation` — pass
- `routes::relation_authority_tests::route_subtype_requires_definitive_negative_authority` — pass
- `types::fits::tests::application_rejects_wrong_kind_and_wrong_value_and_types_the_result` — pass
- `types::fits::tests::const_int_fits_int_through_the_legacy_bridge` — pass
- `types::fits::tests::controlled_classifier_compounds_do_not_mask_operational_failure` — pass
- `types::fits::tests::controlled_value_fit_preserves_nested_relation_budget_and_depth` — pass
- `types::fits::tests::controlled_telescope_retains_pair_allowance_and_cumulative_steps` — pass
- `types::fits::tests::static_value_fits_intersection_conjunctively` — pass
- `types::fits::tests::type_kind_term_fits_type_classifier_and_rejects_value_classifier` — pass
- `types::projection::proven_condition_tests::successful_normalization_reports_used_exact_and_derived_goals_only` — pass
- `types::relation::family_variance_tests::bound_family_covariance_uses_selector_keyed_fragment_subtyping` — pass
- `types::relation::family_variance_tests::exact_family_restriction_certifies_only_visible_required_scope` — pass
- `types::relation::family_variance_tests::declared_rest_family_restriction_retains_only_authenticated_domains` — pass
- `types::relation::family_variance_tests::family_covariance_respects_closed_surface_exactness` — pass
- `types::relation::family_variance_tests::family_restriction_coverage_ignores_optional_requested_entries` — pass
- `types::relation::family_variance_tests::exact_method_parameters_remain_invariant` — pass
- `types::relation::tests::active_pair_is_removed_after_terminal_nested_relation` — pass
- `types::relation::family_variance_tests::unbound_family_receiver_and_fragment_variance_are_independent` — pass
- `types::relation::tests::block_reason_join_is_commutative` — pass
- `types::relation::tests::assignability_rejects_sound_contradiction` — pass
- `types::relation::tests::bounded_relation_handles_budget_and_cancellation` — pass
- `types::relation::tests::class_object_type_refines_testable_instance_bound` — pass
- `types::relation::tests::cv07_tuple_lane_independence` — pass
- `types::relation::tests::conjunction_refutation_survives_earlier_blocked_tuple_element` — pass
- `types::relation::tests::cv08_structural_canonicalization` — pass
- `types::relation::tests::cv09_proper_type_boundary_packs` — pass
- `types::relation::tests::declared_rest_coverage_checks_variance_and_exact_overrides` — pass
- `types::relation::tests::declared_rest_coverage_checks_compatible_exact_shadows` — pass
- `types::relation::tests::declared_rest_coverage_normalizes_split_complete_and_finite_domains` — pass
- `types::relation::tests::direct_superclass_retraction_preserves_generic_template` — pass
- `types::relation::tests::dynamic_boundary_obligation_survives_assignability_projection` — pass
- `types::relation::tests::inc002_labeled_tuple_lane_is_ordered` — pass
- `types::relation::tests::existential_pack_charges_caller_and_preserves_depth_on_cache_hits` — pass
- `types::relation::tests::inc002_source_remainder_cannot_supply_required_labeled_entry` — pass
- `types::relation::tests::inc003_target_union_proof_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc003_target_union_without_proof_stays_blocked` — pass
- `types::relation::tests::inc008_source_union_refutation_survives_earlier_blocked_member` — pass
- `types::relation::tests::inc010_canonical_proof_precedes_parameter_uncertainty` — pass
- `types::relation::tests::inc010_parameter_relations_are_neither_fabricated_proof_nor_refutation` — pass
- `types::relation::tests::intersection_representation_and_glb_laws_are_conservative` — pass
- `types::relation::tests::legacy_refutations_are_not_negative_authority` — pass
- `types::relation::tests::knowledge_to_contract_relation_preserves_real_operands` — pass
- `types::relation::tests::r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch` — pass
- `types::relation::tests::nested_structural_relation_preserves_terminal_outcomes` — pass
- `types::relation::tests::r07_relation_reducer_preserves_non_definitive_failures` — pass
- `types::relation::tests::record_conjunction_preserves_later_definitive_mismatch_after_blocked_field` — pass
- `types::relation::tests::relation_memo_hit_obeys_current_depth_cap` — pass
- `types::relation::tests::sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs` — pass
- `types::relation::tests::scoped_relation_cache_depth_includes_discarded_blocked_branches` — pass
- `types::relation::tests::scoped_relation_cache_hit_replays_extra_without_cloning_entry` — pass
- `types::relation::tests::scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse` — pass
- `types::relation::tests::subtype_relations_hold` — pass
- `types::relation::tests::template_retraction_preserves_direct_superclass` — pass
- `types::relation::tests::template_insertion_does_not_manufacture_direct_superclass` — pass
- `types::relation::tests::unavailable_existential_authority_is_not_a_definitive_refutation` — pass
- `types::relation::tests::type_value_lattice_uses_canonical_carriers_and_bounded_relation` — pass

### Executed integration witnesses
- `semantic::capabilities::authority::assumed_body_yields_satisfied_assumed_validation` — pass
- `semantic::capabilities::authority::established_body_certifies_declared_public_return_without_narrowing_api` — pass
- `semantic::capabilities::authority::invalid_tail_recovery_knowledge_is_not_published_as_proven_return` — pass
- `semantic::capabilities::deep_regressions::closure_alias_invocation_drops_captured_mutable_current_knowledge` — pass
- `semantic::capabilities::deep_regressions::opaque_call_preserves_immutable_local_current_knowledge` — pass
- `semantic::capabilities::derived_conformance::associated_projection_requires_unique_conformance_selection` — pass
- `semantic::capabilities::derived_conformance::assumed_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_conformance` — pass
- `semantic::capabilities::derived_conformance::assumed_trait_evidence_entails_associated_equality` — pass
- `semantic::capabilities::derived_conformance::budget_and_cancellation_preserved_in_rule_proof` — pass
- `semantic::capabilities::derived_conformance::conditional_iterator_feeds_derived_iterable` — pass
- `semantic::capabilities::derived_conformance::definitive_guard_failure_excludes_candidate_after_recursive_guard` — pass
- `semantic::capabilities::derived_conformance::derived_associated_item_normalizes_through_antecedent_evidence` — pass
- `semantic::capabilities::derived_conformance::derived_associated_iterator_is_exact_subject` — pass
- `semantic::capabilities::derived_conformance::derived_equality_solver_consumes_rule_binding` — pass
- `semantic::capabilities::derived_conformance::derived_iterator_rule_satisfies_iterable_contract_using_memoized_iterator_proof` — pass
- `semantic::capabilities::derived_conformance::derived_projection_guards_share_budget_and_absolute_depth` — pass
- `semantic::capabilities::derived_conformance::derived_projection_normalizes_inside_nested_type` — pass
- `semantic::capabilities::derived_conformance::derived_rule_failed_has_no_partial_evidence` — pass
- `semantic::capabilities::derived_conformance::dynamic_does_not_satisfy_trait_contract` — pass
- `semantic::capabilities::derived_conformance::exact_iterator_derives_iterable` — pass
- `semantic::capabilities::derived_conformance::exact_trait_header_proof_publishes_associated_normalized_target_and_trait_arguments` — pass
- `semantic::capabilities::derived_conformance::exact_value_classifier_proof_preserves_operational_outcomes` — pass
- `semantic::capabilities::derived_conformance::exact_witness_normalization_consumes_proof_control` — pass
- `semantic::capabilities::derived_conformance::exact_witness_requires_exclusion_of_unresolved_derived_competitor` — pass
- `semantic::capabilities::derived_conformance::explicit_and_derived_exact_relation_conflict` — pass
- `semantic::capabilities::derived_conformance::explicit_trait_contract_validates_successfully` — pass
- `semantic::capabilities::derived_conformance::generic_derived_associated_projection_remains_symbolic` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_associated_binding_uses_trait_owned_requirement` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_constraint_order_is_fingerprint_stable` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_order_does_not_select_winner` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_parameter_renaming_is_semantically_equal` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_witness_does_not_enter_inherent_surface` — pass
- `semantic::capabilities::derived_conformance::guarded_generic_target_conformance_forms_rule` — pass
- `semantic::capabilities::derived_conformance::generic_target_rule_requires_consequent_trait_ownership` — pass
- `semantic::capabilities::derived_conformance::inherited_exact_witness_resolution_cannot_reset_depth_or_steps` — pass
- `semantic::capabilities::derived_conformance::mutual_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::nested_derived_chain_works` — pass
- `semantic::capabilities::derived_conformance::non_iterator_does_not_derive_iterable` — pass
- `semantic::capabilities::derived_conformance::overlapping_generic_target_rules_are_rejected` — pass
- `semantic::capabilities::derived_conformance::self_cycle_blocks_proof` — pass
- `semantic::capabilities::derived_conformance::trait_contract_does_not_require_associated_declaration_bound_syntax` — pass
- `semantic::capabilities::derived_conformance::trait_contract_constraint_order_is_canonical` — pass
- `semantic::capabilities::derived_conformance::trait_contract_qualified_nested_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_recursive_implication_terminates_without_success` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_associated_item_mismatch` — pass
- `semantic::capabilities::derived_conformance::trait_contract_rejects_nonconforming_associated_iterator` — pass
- `semantic::capabilities::derived_conformance::trait_contract_unknown_own_associated_projection_diagnoses` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_associated_projection_forms` — pass
- `semantic::capabilities::derived_conformance::trait_contract_where_self_forms` — pass
- `semantic::capabilities::derived_conformance::unguarded_generic_target_conformance_is_rejected` — pass
- `semantic::capabilities::existential::any_trait_alias_forms_an_existential_type` — pass
- `semantic::capabilities::existential::associated_type_binding_in_existential_is_diagnosed` — pass
- `semantic::capabilities::existential::child_existential_widens_to_parent_existential` — pass
- `semantic::capabilities::existential::conforming_class_packs_into_existential_of_its_trait_and_supertrait` — pass
- `semantic::capabilities::existential::dispatchability_accepts_instance_only_traits_and_names_each_rejection` — pass
- `semantic::capabilities::existential::existential_does_not_expose_members_of_unrelated_traits` — pass
- `semantic::capabilities::existential::existential_identity_is_exact_trait_reference` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_trait_members` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_where_surfaces_are_visible` — pass
- `semantic::capabilities::existential::formation_of_undispatchable_existential_is_diagnosed_in_callable_and_field_signatures` — pass
- `semantic::capabilities::existential::generic_parameter_bounded_by_trait_packs_in_every_assignability_position` — pass
- `semantic::capabilities::existential::identical_existential_flow_records_no_coercion` — pass
- `semantic::capabilities::existential::multi_application_parent_is_ambiguous_through_an_existential` — pass
- `semantic::capabilities::existential::generic_pack_refreshes_when_generic_bound_changes` — pass
- `semantic::capabilities::existential::non_conforming_class_does_not_pack` — pass
- `semantic::capabilities::existential::pack_and_upcast_sites_are_recorded_in_every_assignability_position` — pass
- `semantic::capabilities::existential::parent_existential_does_not_narrow_to_child_existential` — pass
- `semantic::capabilities::existential::self_in_result_position_erases_to_the_existential` — pass
- `semantic::capabilities::existential::send_through_existential_selects_own_and_inherited_requirements` — pass
- `semantic::capabilities::existential::pack_dependency_refreshes_when_the_conformance_changes` — pass
- `semantic::capabilities::existential::type_test_against_existential_is_static_when_decided_and_diagnosed_otherwise` — pass
- `semantic::capabilities::existential::unconstrained_generic_parameter_records_no_pack_coercion` — pass
- `semantic::capabilities::existential::signature_formation_diagnostic_follows_edits_to_the_named_trait` — pass
- `semantic::capabilities::flow_branches::assumed_type_contradicted_by_runtime_test_degrades_to_inference_conflict_and_stays_reachable` — pass
- `semantic::capabilities::flow_branches::broad_test_on_narrow_assumed_union_preserves_assumed_status` — pass
- `semantic::capabilities::existential::union_pack_records_one_coercion_and_follows_each_member_conformance` — pass
- `semantic::capabilities::flow_branches::canonical_type_test_can_establish_exact_target_from_assumed_parameter` — pass
- `semantic::capabilities::generic_conformance::owner_and_callable_conformance_assumptions_compose_lexically` — pass
- `semantic::capabilities::route_oracle_differential::route_checker_agrees_with_region_oracle` — pass
- `semantic::capabilities::generics::assumed_generic_argument_yields_assumed_generic_return` — pass
- `semantic::capabilities::traits::distinct_literal_trait_arguments_select_distinct_coherent_heads` — pass
- `semantic::capabilities::traits::exact_projection_integration_normalizes_parameter_and_return_witness_contracts` — pass
- `semantic::capabilities::traits::exact_projection_normalization_consumes_published_associated_evidence` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_ambiguity` — pass
- `semantic::capabilities::traits::exact_projection_normalization_preserves_exact_enum_case_identity` — pass
- `semantic::capabilities::traits::generic_trait_associated_projection_retains_abstract_trait_arguments` — pass
- `semantic::capabilities::traits::generic_trait_bounds_preserve_and_validate_literal_arguments` — pass
- `semantic::capabilities::traits::generic_trait_call_publishes_selected_witness_binders_and_checked_proofs` — pass
- `semantic::capabilities::traits::generic_trait_header_prerequisite_unblocks_qualified_projection_alias` — pass
- `semantic::capabilities::traits::generic_trait_witness_binding_transport_does_not_bypass_requirement_bounds` — pass
- `semantic::capabilities::traits::normalized_associated_projection_rejects_incompatible_witness` — pass
- `semantic::capabilities::traits::projection_normalization_propagates_cancellation_and_budget_states` — pass
- `semantic::capabilities::traits::projection_normalization_modes_preserve_symbolic_source_and_unknown_states` — pass
- `semantic::capabilities::traits::runtime_only_data_trait_classifier_is_rejected_before_evidence_publication` — pass
- `semantic::capabilities::traits::source_conformance_projection_normalizes_sibling_bindings_and_local_signatures` — pass
- `semantic::capabilities::traits::source_projection_normalization_detects_recursive_binding_cycles` — pass
- `semantic::capabilities::traits::source_conformance_projection_is_order_independent_and_cycles_are_incomplete` — pass
- `semantic::capabilities::traits::trait_associated_projection_same_spelling_is_trait_owned` — pass
- `semantic::capabilities::traits::trait_associated_projection_formation_is_source_order_independent_and_nested` — pass
- `semantic::capabilities::traits::trait_default_can_use_abstract_associated_projection_and_exact_view_normalizes_it` — pass
- `semantic::capabilities::traits::trait_literal_is_validated_against_its_value_classifier` — pass
- `semantic::capabilities::traits::trait_property_accepts_explicit_ordinary_getter_and_setter_witnesses` — pass
- `semantic::capabilities::typed_routes::bare_never_cannot_form_a_discriminating_route_slot` — pass
- `semantic::capabilities::typed_routes::never_has_no_executable_route_predicate` — pass
- `semantic::capabilities::typed_routes::never_union_nominal_uses_the_inhabited_nominal_region` — pass
- `semantic::capabilities::typed_routes::nominal_and_any_route_forms_without_universe_bootstrap` — pass
- `semantic::capabilities::typed_routes::shared_bare_never_is_also_rejected` — pass
- `semantic::dispatch::differential::candidate_permutations_preserve_canonical_domains_and_selection` — pass
- `semantic::dispatch::differential::duplicate_domain_rejection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::exhaustive_small_product_route_space_agrees_with_oracle` — pass
- `semantic::dispatch::differential::finite_diamond_selection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::missing_meet_rejection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::non_monotone_result_rejection_agrees_with_independent_oracle` — pass
- `semantic::dispatch::differential::static_union_coverage_agrees_with_finite_oracle` — pass
- `semantic::dispatch::differential::static_union_coverage_hole_agrees_with_finite_oracle` — pass
- `semantic::foundations::authority_boundaries::generic_supertype_specialization_materializes_in_live_store` — pass
- `semantic::foundations::authority_boundaries::proven_relation_does_not_upgrade_assumed_actual` — pass
- `semantic::foundations::binding_contracts::eligible_no_evidence_receives_assumption_but_coverage_gap_does_not` — pass
- `semantic::foundations::binding_contracts::established_actual_is_retained_and_validated_against_contract` — pass
- `semantic::foundations::binding_contracts::no_contract_keeps_current_fact_unconstrained` — pass
- `semantic::foundations::binding_contracts::refuted_contract_does_not_replace_actual_knowledge` — pass
- `semantic::capabilities::traits::unknown_trait_associated_projection_reports_written_name` — pass
- `semantic::foundations::canonical_call_application::assumed_receiver_caps_fixed_method_result` — pass
- `semantic::foundations::canonical_call_application::generic_call_on_assumed_receiver_is_capped` — pass
- `semantic::foundations::generic_application::result_only_generic_uses_expected_context_as_assumed_selection` — pass
- `semantic::foundations::generic_inference_proof_integrity::dependent_generic_conflict_does_not_publish_partial_specialization` — pass
- `semantic::foundations::generic_inference_proof_integrity::dynamic_generic_premise_produces_dynamic_dependent_result` — pass
- `semantic::foundations::generic_inference_proof_integrity::dynamic_non_return_generic_premise_keeps_fixed_return_known` — pass
- `semantic::foundations::generic_inference_proof_integrity::expected_result_cannot_upgrade_unresolved_generic_premise` — pass
- `semantic::foundations::generic_inference_proof_integrity::generic_argument_conflict_targets_failing_argument_range` — pass
- `semantic::foundations::generic_inference_proof_integrity::generic_known_argument_still_publishes_established_result` — pass
- `semantic::foundations::generic_inference_proof_integrity::unresolved_generic_premise_blocks_call_without_erasing_fixed_return` — pass
- `semantic::foundations::generic_inference_proof_integrity::unresolved_required_generic_premise_prevents_known_dependent_result` — pass
- `semantic::foundations::generic_inference_proof_integrity::labeled_generic_conflicts_keep_the_failing_argument_range_at_each_position` — pass
- `semantic::foundations::record_rows_field_keys::anonymous_record_key_domains_retain_distinct_canonical_row_and_type_identities` — pass
- `semantic::foundations::record_rows_field_keys::canonical_row_rejects_exact_duplicates_for_every_field_key_kind` — pass
- `semantic::foundations::record_rows_field_keys::canonical_row_identity_is_order_independent_for_mixed_field_keys` — pass
- `semantic::foundations::record_rows_field_keys::covering_materialization_recurses_through_row_projection_carriers` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_relation_preserves_query_budget_and_cancellation` — pass
- `semantic::foundations::record_rows_field_keys::key_domain_union_with_unresolved_parameter_does_not_claim_absence` — pass
- `semantic::foundations::record_rows_field_keys::self_specialization_recurses_through_all_record_row_carriers` — pass
- `semantic::foundations::record_rows_field_keys::lookup_unordered_field_distinguishes_fixed_tail_absent_and_unknown` — pass
- `semantic::foundations::record_rows_field_keys::self_specialization_recurses_through_generic_constraint_trait_arguments` — pass
- `semantic::foundations::record_rows_field_keys::solver_lacks_preserve_exact_identity_for_all_field_key_kinds` — pass
- `semantic::foundations::record_rows_field_keys::solver_merges_mixed_canonical_prefixes_and_keeps_same_text_keys_distinct` — pass
- `semantic::foundations::record_rows_field_keys::subtype_checks_fixed_keys_and_row_tails_against_key_domains` — pass
- `semantic::foundations::record_rows_field_keys::subtype_optional_absence_uses_source_tail_key_membership` — pass
- `semantic::foundations::record_rows_field_keys::tail_key_and_value_domains_are_retained_and_must_be_proper_types` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_ordered_label_relation` — pass
- `semantic::foundations::record_rows_field_keys::solver_correspondence_handles_ten_thousand_field_prefixes` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_required_never_preserves_shape_but_is_bottom` — pass
- `semantic::foundations::type_model::inheritance_cycle_terminates_and_refutes` — pass
- `semantic::foundations::type_model::relation_outcomes_distinguish_terminal_states` — pass
- `semantic::foundations::type_model::structural_family_width_subtyping_and_member_relation` — pass
- `semantic::foundations::stable_tuple_relation::stable_tuple_production_relation_matches_independent_oracle` — pass
- `semantic::incremental::checker_dependencies::declaration_metadata_read_records_declaration_shell_dependency` — pass
- `semantic::incremental::checker_dependencies::legacy_universe_core_path_is_not_a_dependency_sentinel` — pass
- `semantic::incremental::checker_dependencies::unresolved_type_lookup_records_negative_linked_interface_dependency` — pass
- `semantic::incremental::checker_dependencies::canonical_universe_reads_track_canonical_query_dependencies` — pass
- `semantic::incremental::combined_conformance::negative_witness_route_becoming_present_replans_exact_conformance_head` — pass
- `semantic::incremental::db::base::callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing` — pass
- `semantic::incremental::db::base::reverse_invalidation_reaches_full_dependency_closure_deterministically` — pass
- `semantic::incremental::db::incremental::record_dependency_rejects_ready_but_unvalidated_dependency` — pass
- `semantic::incremental::module_functions::f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present` — pass
- `semantic::incremental::module_functions::f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers` — pass
- `semantic::incremental::type_store_revisions::cancelled_update_preserves_last_known_good` — pass
- `semantic::incremental::combined_conformance::ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets` — pass
- `semantic::incremental::type_store_revisions::publication_effects_distinguish_initial_graph_build_from_body_edit` — pass
- `semantic::integration::phase_evidence::attribute_argument_roots_emit_exact_prelude_and_import_reads` — pass
- `semantic::integration::phase_evidence::attribute_argument_dynamic_trait_send_falls_back_to_runtime_imports` — pass
- `semantic::integration::proof_refinement::branch_local_proof_refinement_escape_is_rejected_at_join` — pass
- `semantic::integration::proof_refinement::open_runtime_proof_branch_does_not_publish_runtime_evidence` — pass
- `semantic::integration::proof_refinement::consumed_branch_proof_does_not_taint_a_later_independent_result` — pass
- `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget` — pass
- `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals` — pass

### Separately rerun open failures
- `semantic::capabilities::traits::const_data_trait_argument_matches_the_same_value_in_a_generic_target` — reproduced
- `semantic::capabilities::traits::const_data_qualified_variant_source_form_matches_canonical_value_and_bounds` — reproduced
- `semantic::integration::phase_evidence::attribute_argument_selected_callable_emits_external_owner_requirement` — reproduced

313 selected executions passed; three additional known failures reproduced.

## REL-GAP-05 — static proof predicate authority

Continuation baseline `50f88bba8` plus concurrent local changes,
2026-12-15. This slice shares definitive-negative subtype projection
between checked predicates and native type comparisons, rejects
negative conformance predicate admission when nominal providers or
the requested trait surface are absent, and preserves ambiguity and
internal failure as non-Boolean outcomes. The existing nonrigid
equivalence residual and static membership classification are unchanged.

New witnesses:
- `static_subtype_predicate_requires_definitive_refutation`
- `static_proof_branch_does_not_select_false_without_conformance_authority`

Initial debug compilation failed before test execution: adding the
distinct proof-internal error required a matching fingerprint arm;
the concurrently modified Range metadata importer also attempted
`map_err` on the nonfallible `intern_range` return. The new error now
has distinct tag 25, and the stale Range call was reconciled with its
current signature without changing Range validation. Rebuild is
required; no passing count or fresh-executable claim is made here.

Scope exclusions: the existing Missing producers are not all
authenticated, the static evaluator does not yet propagate the full
derived-rule index, and static proof-session identity remains open.
The new branch witness was not independently run on a pre-change
executable. Prior cumulative qualification is not inherited by fiat.


### First successful rebuild (before structural-authority correction)

- Debug build passed (1m 40s, including lock wait); both new focused
  witnesses passed. The expanded unit selection passed 161/161.
- All previous 176 integration witnesses passed across the first
  expanded selection and its interrupted-test continuation.
- Expanded integration selection (257 unique witnesses): 239 passed,
  17 assertion failures, one stack-overflow abort. The 44 tests not
  reached before the abort were exercised separately (33 passed,
  11 failed). Six earlier failures and the stack overflow reproduced
  in isolated rechecks.
- Strict private-item Rustdoc passed (59.39s, including lock wait).
- All three previously open integration failures reproduced with
  their original signatures (0/3).
- The new static nominal authority gate was too strict for the
  compiler-derived Product predicate: ProductFalse incorrectly
  blocked. The structural/dispatch provider distinction is now
  implemented; qualification of that correction requires a fresh
  executable. This is a discovered regression of this tranche,
  not an attributed concurrent failure. The other newly exposed
  failures have not been causally attributed.

Assertion failures on that executable:
- `semantic::integration::proof_refinement::concrete_static_type_application_reads_checked_constant_in_binding_annotation`
- `semantic::integration::proof_refinement::concrete_static_type_application_reads_imported_constant`
- `semantic::integration::proof_refinement::const_product_reaches_projected_canonical_statically`
- `semantic::integration::proof_refinement::nested_static_tuple_iteration_budgets_scale_with_the_unrolled_extent`
- `semantic::integration::proof_refinement::nested_static_tuple_iteration_rejects_unapproved_comparison_in_canonical_lowering`
- `semantic::integration::proof_refinement::static_type_tuple_iteration_rejects_out_of_range_index`
- `semantic::integration::static_recursive_evaluation::checked_pack_construction_preserves_both_lanes_from_source`
- `semantic::integration::static_recursive_evaluation::iterative_source_pack_count_specializes_open_value_to_cold_result`
- `semantic::integration::static_recursive_evaluation::open_match_scrutinee_defers_without_losing_arm_order`
- `semantic::integration::static_recursive_evaluation::partially_known_data_preserves_components_and_specializes`
- `semantic::integration::static_recursive_evaluation::partially_known_variant_preserves_constructor_and_specializes`
- `semantic::integration::static_recursive_evaluation::proof_residuals_specialize_through_structural_and_user_conformance`
- `semantic::integration::static_recursive_evaluation::query_dependent_static_applications_are_not_memoized`
- `semantic::integration::static_recursive_evaluation::recursive_activation_shadowing`
- `semantic::integration::static_recursive_evaluation::recursive_cycle_is_observed_only_in_the_selected_match_arm`
- `semantic::integration::static_recursive_evaluation::source_pack_spread_concat_and_prepend`
- `semantic::integration::static_recursive_evaluation::source_pack_spread_uses_checked_constructor_lanes`

Process-aborting witness (also reproduced in isolation):
- `semantic::integration::static_definition_bodies::static_while_uses_loop_control_work_and_rejects_while_true_as_static_control`

Raw receipts: `/tmp/telos-rel-gap-05-static-predicate-{rebuild,focused-telos_semantic,focused-semantic,unit,integration,remaining,failed-recheck,stack-recheck,open-recheck,rustdoc}.*`.
No full-suite certification or causal claim for the other failures.

### Structural-authority follow-up

The first follow-up build was blocked by a concurrent Range evaluator
change that passed an unwrapped u64 to charge_value_size, whose argument
is Result<u64, StaticValueCostError>. The call now passes the original
range_shallow_bytes result to the existing metering helper, preserving
the established overflow and cancellation paths. No semantic budget
limit was weakened.

The structural predicate correction distinguishes nominal discovery
from compiler-owned Product/Sum and Behavioral/Protocol classification.
The latest debug receipt is `/tmp/telos-rel-gap-05-static-predicate-final-build.jsonl`;
only a successful build-finished record and subsequent execution
can qualify this correction.

Four newly exposed proof-refinement failures reproduce the same
stable-project-identity diagnostic as the two original const-data
failures. Their source-independent identity investigation must now
include all six fixtures. Other failures include runtime-only data
construction, tuple/pack kind and binding diagnostics, a query-budget
memoization assertion, and the independently reproduced stack overflow.
They remain separate investigations, with no baseline attribution.

### Final focused qualification

- Fresh debug build passed: 1m 05s (unoptimized test profile).
- Focused witnesses passed (2 unit, 5 integration):
  - `static_eval::machine::terminal_outcome_tests::static_subtype_predicate_requires_definitive_refutation`
  - `static_eval::machine::terminal_outcome_tests::native_proper_type_relation_preserves_direction_and_terminal_outcomes`
  - `semantic::integration::static_recursive_evaluation::canonical_static_membership_propagates_exhausted_relation_budget`
  - `semantic::integration::static_recursive_evaluation::static_proof_branch_does_not_select_false_without_conformance_authority`
  - `semantic::integration::proof_refinement::closed_false_equivalence_selects_the_next_branch`
  - `semantic::integration::static_recursive_evaluation::open_proof_goals_are_preserved_as_typed_proof_residuals`
  - `semantic::integration::static_recursive_evaluation::proof_residuals_specialize_through_structural_and_user_conformance`
- Expanded unit selection rerun on the final executable: 161/161.
- ProductFalse regression resolved by the structural authority distinction.
- The other sixteen expanded assertion failures and isolated stack abort are not claimed resolved; they were observed on the preceding executable.

Additional unit witnesses beyond the previous 137 passing inventory:
- `static_eval::machine::terminal_outcome_tests::native_proper_type_relation_preserves_direction_and_terminal_outcomes`
- `static_eval::machine::terminal_outcome_tests::selector_slot_copy_is_charged_only_for_a_view`
- `static_eval::machine::terminal_outcome_tests::static_subtype_predicate_requires_definitive_refutation`
- `static_eval::machine::terminal_outcome_tests::static_testability_uses_paired_exact_values_and_shared_budget`
- `static_eval::machine::terminal_outcome_tests::unknown_blocked_and_dynamic_projection_states_remain_distinct`
- `static_eval::machine::terminal_outcome_tests::value_and_type_parameters_reify_distinctly_with_the_same_exact_binding`
- `static_value::membership::tests::bounded_membership_preserves_cancellation_and_shared_budget`
- `static_value::membership::tests::intersection_with_open_factor_retains_decisive_refutation`
- `static_value::membership::tests::malformed_membership_target_is_not_negative_evidence`
- `static_value::membership::tests::membership_does_not_refute_blocked_or_incomplete_relation`
- `static_value::membership::tests::membership_in_open_target_is_unknown`
- `static_value::membership::tests::nested_structural_targets_retain_open_evidence`
- `static_value::membership::tests::reified_value_membership_distinguishes_bound_from_testability`
- `static_value::membership::tests::scalar_exact_membership_uses_canonical_value_identity`
- `static_value::membership::tests::scalar_membership_respects_union_members_and_refutations`
- `static_value::membership::tests::test_carrier_satisfies_testof_and_subtype_while_uncertified_type_remains_unknown`
- `static_value::membership::tests::type_value_exact_membership_uses_value_identity`
- `static_value::membership::tests::type_value_is_member_of_type_form_of_its_kind_only`
- `static_value::membership::tests::union_exact_alternative_is_proved_without_ordinary_classifier`
- `static_value::membership::tests::union_exact_mismatch_defers_to_matching_alternative`
- `static_value::membership::tests::union_unavailable_classifier_without_proof_is_unknown`
- `static_value::membership::tests::union_with_open_alternative_retains_decisive_membership`
- `static_value::membership::tests::union_without_matching_alternative_refutes`
- `static_value::membership::tests::unit_value_is_member_of_unit_and_any_and_refutes_never`

Raw final receipts: `/tmp/telos-rel-gap-05-static-predicate-final-*`.

### Final cumulative rerun

- Final executable: all 176 previously passing integration witnesses passed again (42.18s).
- Final strict Rustdoc passed (28.67s).
- All 313 historical passing witnesses retained; expanded unit selection 161/161.
- Both new focused witnesses passed. The complete expanded integration selection was not repeated after the structural correction; its remaining 16 assertion failures and stack-overflow witness remain open.
- This qualifies the scoped static predicate correction, not candidate-discovery completeness or full-suite closure.


## REL-GAP-05 — candidate discovery authority

Continuation baseline `50f88bba8` plus concurrent local changes,
2026-12-15. NEG-DISCOVERY first enforcement slice: provider presence
and fallible candidate instantiation. Proof-side discovery retains
unresolved applications; missing supertrait closure and omitted rule
authority block definitive absence and uniqueness. Static evaluator
and workspace callers supply the derived-rule index explicitly.
The compatibility raw vector APIs and Boolean head matcher are
not yet proof-authoritative.

The new unit witnesses distinguish empty versus absent providers and
a relevant underdetermined inherited head versus an unrelated head.
The prior static branch fixture now additionally omits only the
derived-rule provider for both positive and negative goals. Existing
direct proof fixtures use their actual snapshot rule indexes.
The lexical receiver-identity test now expects underconstrained blockage
for nonidentical receiver goals rather than a definitive negative.

Initial debug build failed on a private import in the new synthetic
unit witness; the import was corrected to its defining identity module.
No successful fresh executable receipt was available at the time
of this entry. Qualification requires a separate successful build and
test execution. Debug only, configured compiler flags retained; no
staging or commit.

### Executable qualification

- Fresh debug build succeeded (1m 04s); selected unit tests: 163/163
  (including both new discovery witnesses).
- First historical integration selection: 176/180. Four direct proof
  fixtures omitted their actual snapshot derived-rule index, yielding
  Blocked(SuppressedDependency). Migrated snapshot-backed fixture contexts
  in derived_conformance, conditional_conformance and supertraits to
  explicitly supply their existing rule index; no proof or budget
  assertions were weakened.
- Final debug build succeeded (25.44s); all 180 historical and focused
  integration witnesses passed (48.62s).
- Expanded selection of 281 tests aborted on
  conditional_conformance::cv13_two_level_finite_recursive_success.
  The retained pre-change executable semantic-72f7307cefbaa030
  independently reproduced the same stack overflow (exit 134).
  The remaining expanded selection is not fully qualified.
- Receipts: /tmp/telos-neg-discovery-unit.log,
  /tmp/telos-neg-discovery-qualified-build.jsonl,
  /tmp/telos-neg-discovery-final-baseline.log,
  /tmp/telos-neg-discovery-qualified-integration.log,
  /tmp/telos-neg-discovery-prechange-cv13.log.

Scoped provider/instantiation authority is qualified. NEG-DISCOVERY
remains open for directional mismatch authority, raw resolver
integration and the other limitations listed in section 11.12.


## REL-GAP-05 — directional discovery authority

Continuation baseline `50f88bba8` plus local changes, 2026-12-15.
The observed candidate queries admit successful directional matches,
certify fixed disagreement on failed matches, and retain unresolved
comparisons. Request-side type captures are rigid in discovery mode.
Inherited and guarded-rule argument inequality is not itself an
exclusion certificate. The contradiction traversal does not establish
positive matches or certify unsupported structural forms.

New witnesses:
- `impls::completeness_tests::directional_discovery_requires_rigid_disagreement_and_keeps_bindings_atomic`
- `generic_evidence::refinement_tests::directional_discovery_unresolved_trait_argument_cannot_publish_missing`

The first tests rigid nominal and repeated-binder disagreement,
projection/parameter uncertainty, same-impl request rigidity, and
order-independent decisive exclusion. The second exercises the actual
proof evaluator with an eligible nominal head and an open request
trait argument, with and without independent rigid contradiction.

Qualification is based on fresh debug executables, not inherited
passing counts. The retained prior witness logs provide the exact
test selection. Shared Cargo lock contention with parallel Range
qualification is retained in the build receipt. No staging or commit.

### Executable qualification

- Fresh debug library and integration build passed, 3m 22s including
  shared Cargo lock wait. Receipt: /tmp/telos-neg-directional-build.jsonl.
- Historical unit selection plus the two new witnesses: 165/165
  passed (1.56s), /tmp/telos-neg-directional-unit.log.
- Historical integration selection: 180/180 passed (61.29s),
  /tmp/telos-neg-directional-integration.log.
- Strict private-item Rustdoc was attempted but dependency checking
  failed in telos-compiler-artifact/src/semantic/static_value.rs:
  the checked telos-type-meta metadata did not expose range_value or
  StaticValueNode::Range (E0432/E0433/E0599). Both exist in the live
  source tree. This compilation mismatch was not attributed to the
  directional changes or repaired in the parallel Range work.
  Receipt: /tmp/telos-neg-directional-rustdoc.log.
- Targeted diff and whitespace checks passed. Expanded conformance
  and full semantic suites were not rerun. The previously reproduced
  cv13 stack overflow remains open.

Qualified scope: rigid exclusion of failed directional matches and
request capture rigidity; not arbitrary semantic disjointness,
full positive matcher normalization, resource accounting, raw
resolver admission, or global DB discovery-frontier completeness.


## REL-GAP-05 — raw exact witness discovery authority

Continuation baseline `50f88bba8` plus shared worktree changes,
2026-12-15. Raw exact resolution consumes typed discovery and preserves
direct-head precedence. The inherited path retains unresolved and
invalid competitors instead of admitting its first unique apparent
success. Raw source-head instantiation is separated from candidate
selection. The raw prerequisite presence check preserves unresolved
discovery when no head matches.

New witnesses:
- `impls::completeness_tests::raw_conformance_candidate_reduction_retains_stronger_failures`
- `semantic::capabilities::supertraits::raw_exact_resolution_requires_exclusion_of_unresolved_direct_and_inherited_competitors`

The integration witness injects discovery-only heads into a clone
of an existing source-published index; it does not fabricate positive
witness plans. It distinguishes direct and inherited successful
baseline evidence, definitive absence, open request and competing
arguments, unbound inherited parameters, unrelated heads, unavailable
trait surfaces, and an invalid competing source with no plan.
Raw evidence is not yet a completed generic proof; guarded-rule
selection, trait-header discharge, global DB discovery-frontier
authority, and cross-engine normalization identity remain open.

### Executable qualification

- Fresh debug library/integration build passed (1m 38s including
  shared Cargo lock wait).
- Cumulative unit selection: 166/166 passed (4.66s).
- Cumulative integration selection: 181/181 passed (154.21s).
- Expanded raw implementation-query and supertrait selection:
  75/79 passed (146.62s), including the new competitor witness.
  All four failures reproduced against the retained earlier executable
  semantic-72f7307cefbaa030, which predates this raw-resolution slice,
  with matching failure signatures:
  - conformance_witness_plan_selects_data_component_without_fabricating_getter
  - exact_data_component_witness_specializes_target_and_trait_parameters
  - exact_case_conditional_precedence_shadows_root_requirement
  - test_rejected_duplicate_inherent_impl_keeps_accepted_computed_key_owner
  The first two concern data-component witness selection, the third
  missing exact-case conditional dispatch selection, and the fourth
  unstable symbolic static-constant project identity. No assertion
  was weakened and no causal repair is claimed for these failures.
- Targeted diff and documentation checks passed. Full-suite and strict
  Rustdoc qualification were not repeated in this slice.

Receipts:
- /tmp/telos-neg-raw-build.jsonl
- /tmp/telos-neg-raw-unit.log
- /tmp/telos-neg-raw-integration.log
- /tmp/telos-neg-raw-expanded.log
- /tmp/telos-neg-raw-prechange.log
- /tmp/telos-neg-raw-prechange-duplicate.log

Scoped raw witness selection is qualified. The global database
discovery frontier remains open: its precomputed exact candidate
vector, dependency edges and input fingerprint do not yet carry the
unresolved inventory or a complete inherited discovery observation.
Subsequent work must authenticate that frontier without treating raw
source presence as completed proof authority.


## REL-GAP-05 — global database discovery frontier

Continuation baseline `2f9bcc686` plus shared worktree changes,
2026-12-15. Global proof input identity and dependency capture consume
one prepared discovery inventory. This retains unresolved exact and
inherited applications, exact substitutions, target-wide membership,
inspected trait surfaces, and relevant witness plans. The existing
session-local discovery roots now participate in global proof
invalidation, including nested publication and suspension. Partition
fingerprints include declared impl parameter inventories. Portable
artifact policy is unchanged.

New witnesses:
- `db::query::generic_conformance_query_tests::global_discovery_observes_unresolved_exact_head_and_retires_negative_proof`
- `semantic::incremental::derived_conformance::global_conformance_observes_third_module_inheritance_and_surface_changes`

The database witness demonstrates an empty exact bucket, emergence
of an unresolved candidate without a witness plan, invalidation of
published negative authority, blocked proof publication, and recovery
of definitive absence after removal. The source-level witness changes
only a third-module implementation or its child-trait implication:
negative, positive, negative, positive, negative. It verifies exact
and target-wide partition observations, inspected child surface
observations, root currency and recomputation, and consumer diagnostics.
The direct parent bucket stays unchanged throughout.

### Executable qualification

- Fresh debug library/integration build passed (1m 19s).
- Both focused new witnesses passed independently.
- Cumulative unit selection: 169/169 passed (1.07s).
- Cumulative integration selection: 187/187 passed (66.90s).
  Includes prior witnesses plus caller-control, body-edit reuse and
  inherited discovery/witness-plan invalidation coverage.
- Qualification ran against the shared worktree, not an isolated
  checkout of the selectively staged commit. Full-suite, strict
  Rustdoc and perf-feature qualification were not repeated.

Receipts:
- /tmp/telos-neg-db-frontier-build.jsonl
- /tmp/telos-neg-db-frontier-telos_semantic-focused.log
- /tmp/telos-neg-db-frontier-semantic-focused.log
- /tmp/telos-neg-db-frontier-unit.log
- /tmp/telos-neg-db-frontier-integration.log

Qualified scope: typed preflight discovery identity and selected
session-local membership/surface invalidation. This does not certify
all nested normalization or lexical implication observations, fully
metered discovery, or cross-engine completed proof identity.


## REL-GAP-05 — lexical implication authority

Continuation baseline `eef880046` plus shared worktree changes,
2026-12-15. Lexical conformance and header-equivalence searches now
retain unresolved implication routes and unavailable surface authority.
Rigid disagreement excludes a candidate without conflating an open
comparison with a negative proposition. Direct source parameters
remain rigid rather than fresh matching variables. Independent positive
assumed or nominal evidence retains its existing authority.

New unit witnesses:

- `generic_evidence::refinement_tests::lexical_implication_retains_unresolved_paths_without_competing_with_positive_assumptions`
- `generic_evidence::refinement_tests::lexical_header_equivalence_preserves_missing_surface_and_unresolved_arguments`

The first verifies open requested subjects and trait arguments,
independent rigid exclusion, directional source parameter rigidity,
explicit lexical equality transport, inherited implication, missing
surface observations, and independent positive assumptions. The
second verifies both equality orientations, malformed arity,
unresolved comparisons, missing header surfaces, and successful
independent implication.

### Executable qualification

- Initial fresh debug library/integration build passed (1m 52s,
  including shared Cargo lock wait).
- Initial cumulative unit selection: 171/171 passed.
- Initial integration selection: 186/187 passed. The existing
  `direct_conformance_proof_preserves_exact_and_terminal_outcomes`
  witness exposed an overly conservative blockage for a closed
  nominal query against an unrelated rigid lexical parameter.
  Corrected directional implication exclusion, added reverse-direction
  and explicit-equality cases, and retained the existing assertion.
- Final fresh debug build passed (16.65s).
- Final cumulative unit selection: 171/171 passed (1.10s).
- Final cumulative integration selection: 187/187 passed (79.21s).
- Qualification used the shared worktree and debug profile with the
  configured build flags/cache. No isolated-checkout, full-suite,
  Rustdoc, or performance-feature qualification is claimed.

Receipts:

- /tmp/telos-neg-lexical-build.jsonl
- /tmp/telos-neg-lexical-unit.log
- /tmp/telos-neg-lexical-integration.log
- /tmp/telos-neg-lexical-final-build.jsonl
- /tmp/telos-neg-lexical-final-unit.log
- /tmp/telos-neg-lexical-final-integration.log

Qualified scope: typed lexical implication admission and exclusion,
including observed missing surfaces when the contextual collector is
enabled. Full fallible Self/parameter header formation, complete
cross-consumer observation transport, trait argument normalization,
and controlled discovery traversal remain open.


## REL-GAP-05 — controlled candidate and implication traversal

Continuation baseline `8598366f2` plus shared worktree changes,
2026-12-15. Controlled candidate scans return complete inventories
or explicit operational interruption. The raw resolver and generic
proof evaluator share the caller budget across candidate visits,
top-level directional equations, contradiction worklist entries,
supertrait surface/edge traversal, lexical scans and lexical header
obligation inventory charging. Supertrait expansion observes
absolute depth and peak-depth accounting. Interrupted proof memo
entries remain unpublished.

New unit witnesses:

- `impls::completeness_tests::controlled_discovery_does_not_publish_partial_candidate_inventory`
- `generic_evidence::refinement_tests::controlled_supertrait_and_lexical_scans_share_budget_and_depth`

The first checks exact and target-wide scans interrupted after an
initial admitted head, complete scans, contradiction certification
interrupted after a failed positive comparison, and pre-cancellation.
The second checks inherited depth exhaustion and every insufficient
step allowance before a successful lexical inherited proof, including
removal of interrupted memo entries.

### Executable qualification

- Fresh debug library/integration build passed (2m 39s including
  shared Cargo lock contention).
- Cumulative unit selection: 173/173 passed (1.15s).
- Cumulative integration selection: 187/187 passed (67.13s).
- Targeted diff and whitespace checks passed.
- Qualification used the shared development worktree and configured
  debug build cache; no isolated-checkout, full-suite, Rustdoc or
  performance-feature qualification is claimed.

Receipts:

- /tmp/telos-neg-control-build.jsonl
- /tmp/telos-neg-control-unit.log
- /tmp/telos-neg-control-integration.log

Qualified scope: control of the candidate scan, top-level directional
equations, candidate contradiction worklist, and observed supertrait
and lexical traversal. Recursive positive matcher internals, candidate
vector collection, parameter/substitution internals, standalone rigid
comparisons and global database preflight/publication remain outstanding.
The next slice must ensure the database frontier and nested publication
borrow the existing resource authority rather than repeat unmetered
discovery.


## REL-GAP-05 — controlled database discovery and publication

Continuation baseline `565c8e577` plus shared worktree changes,
2026-12-15. The global proof provider uses controlled discovery
before input identity and reuse, during dependency capture, and
during nested proof publication and suspension. Partition fingerprint
traversal, candidate and guarded-rule input entries, and authority
observation visits charge the same caller budget. Operational
interruption of the root records a terminal state and preserves its
previous dependency frontier without retaining a current Ready
proof. Nested publication checks depth and cannot publish an
interrupted parent; completed independent child products can remain
published.

New unit witness:

- `db::query::generic_conformance_query_tests::database_discovery_controls_preflight_reuse_and_nested_publication`

The witness exercises budget consumption on cold publication and
cached reuse, insufficient preflight allowance, root currentness and
dependency retention, recovery, nested completed-memo publication,
insufficient nested allowance, graph depth and pre-cancellation.

### Executable qualification

- Fresh debug library/integration build passed (1m 03s, including
  shared Cargo lock contention).
- Cumulative unit selection: 174/174 passed (1.09s).
- Cumulative integration selection: 187/187 passed (67.61s).
- Targeted diff and whitespace checks passed.
- Qualification used the shared development worktree and configured
  debug compiler cache. No isolated-checkout, full-suite, Rustdoc,
  or performance-feature qualification is claimed.

Receipts:

- /tmp/telos-neg-db-control-build.jsonl
- /tmp/telos-neg-db-control-unit.log
- /tmp/telos-neg-db-control-integration.log

Qualified scope: controlled global database traversal boundaries.
Structural hashing, positive matcher recursion, candidate-vector
collection, parameter/substitution internals and standalone rigid
comparisons remain unmetered within individual charged operations.
The separate session-level discovery-root refresh is not changed.
Preflight and proof evaluation still independently traverse and
charge discovery; PROOF-SESSION must reconcile their identities
and observation transport.


## REL-GAP-05 — controlled recursive positive matching

Continuation baseline `0897170f9` plus shared worktree changes,
2026-12-15. Recursive positive head matching, heterogeneous arguments,
occurs checking and impl-parameter collection propagate DiscoveryStop
without collapsing interruption into a mismatch. Short-circuit semantics
and speculative binding isolation are retained. Proof-facing exact and
target-wide discovery use the enclosing absolute depth and update peak
depth. Existing compatibility entry points retain unbounded traversal.

New unit witness:

- `impls::completeness_tests::recursive_directional_matching_preserves_stops_and_absolute_depth`

The witness checks nested application matching, identical-composite
parameter collection, occurs-check traversal, each insufficient step
allowance, absolute-depth interruption, rigid mismatch certification
after completed matching, and pre-cancellation. The existing partial
inventory test retains its interruption assertion with revised exact
step counts for recursive identity-parameter traversal.

### Executable qualification

- Initial debug library/integration build passed (93.02s).
- Fresh rebuild after adding the witness passed (54.52s).
- Cumulative unit selection: 175/175 passed (1.08s).
- Cumulative integration selection: 187/187 passed (81.87s).
- Targeted diff validation passed.
- Qualification used the shared development worktree and configured
  debug compiler cache; no isolated-checkout, full-suite, Rustdoc or
  performance-feature qualification is claimed.

Receipts:

- /tmp/telos-neg-recursive-control-build.jsonl
- /tmp/telos-neg-recursive-control-final-build.jsonl
- /tmp/telos-neg-recursive-control-unit.log
- /tmp/telos-neg-recursive-control-integration.log

Qualified scope: recursive matching and existing parameter collection
traversal. The legacy directional classifier shortcut still uses its
separate allowance; substitution, internal pack projection, behavioral
surface collapse, candidate collection, standalone rigid comparisons,
structural fingerprints and session-level discovery refresh remain
separate control boundaries.


## REL-GAP-05 — controlled directional classifier and candidate formation

Continuation baseline `ca173b4b6` plus shared worktree changes,
2026-12-15. Directional value classifier evaluation now borrows the
caller budget, cancellation token, relation-pair allowance and depth
coordinates. Classifier internal failures propagate through DiscoveryStop
to raw, generic and database proof outcomes. Compatibility matching
retains its existing residual-fit policy. Candidate formation charges
binding construction, argument instantiation boundaries and declared
parameter completeness checks. Exact discovery controls behavioral
surface collapse.

New unit witness:

- `impls::completeness_tests::directional_classifier_uses_caller_resource_authority`

The witness checks compound-classifier value capture, every insufficient
step allowance before completion, depth exhaustion, mismatching values
and pre-cancellation. It does not independently inject internal relation
failure or exercise every candidate formation constructor.

### Executable qualification

- Fresh debug library/integration build passed (2m 01s).
- Cumulative unit selection: 176/176 passed (1.10s).
- Cumulative integration selection: 187/187 passed (67.25s).
- Targeted diff and whitespace checks passed.
- Qualification used the shared development worktree and configured
  debug compiler cache. No isolated-checkout, full-suite, Rustdoc or
  performance-feature qualification is claimed.

Receipts:

- /tmp/telos-neg-classifier-control-build.jsonl
- /tmp/telos-neg-classifier-control-unit.log
- /tmp/telos-neg-classifier-control-integration.log

Qualified scope: directional classifier control and outer candidate
formation. Recursive substitution internals remain uncontrolled; the
fallible path delegates to legacy reconstruction for several
constructors and record rows. The next slice must reconcile these
traversals with typed operational interruption, rather than claiming
recursive substitution is controlled by the outer argument charge.
Internal pack projection, structural fingerprints, standalone rigid
comparisons, candidate collection and session-level refresh remain
separate boundaries.


## REL-GAP-05 — controlled canonical substitution traversal

Continuation baseline `f35a3c46d` plus shared worktree changes,
2026-12-15. Checked and compatibility substitution traversals now
propagate typed operational interruption without a separate preflight.
Controlled memo reuse is scoped by absolute depth and reconstruction
policy; completed same-depth hits are charged. Compatibility memo
lookup retains depth-independent shared-policy semantics. Candidate
argument instantiation, supertrait argument specialization, generic
obligations, guarded-rule arguments and value classifier telescopes
use controlled substitution. Sequential specialization also has a
controlled entry point.

New unit witnesses:

- `types::substitution::analysis_map_tests::controlled_substitution_charges_recursive_rows_and_depth_sensitive_memo_reuse`
- `types::substitution::analysis_map_tests::controlled_substitution_separates_pack_formation_failure_from_resource_stop`
- `generic_evidence::refinement_tests::generic_obligation_specialization_preserves_operational_substitution_stops`

The witnesses verify checked and legacy recursive traversal, row fields,
depth-sensitive DAG reuse, step exhaustion at every insufficient
allowance in the selected fixtures, sequential specialization,
cancellation (including empty substitution), separation of duplicate-label
pack formation failure from operational exhaustion, and propagation
through generic equivalence specialization.

### Executable qualification

- Initial debug library/integration build passed (1m 11s).
- Fresh build including regression witnesses passed (26.37s).
- Expanded unit selection: 188/188 passed (2.13s), including the
  previous 176-test selection, three new witnesses and existing
  substitution, classifier and lambda tests.
- Expanded integration selection: 188/188 passed (85.92s), including
  the previous 187-test selection and the checked labeled-pack duplicate
  regression.
- Targeted diff validation passed.
- Qualification used the shared development worktree and configured
  debug compiler cache; no isolated-checkout, full-suite, Rustdoc or
  performance-feature qualification is claimed.

Receipts:

- /tmp/telos-neg-substitution-control-build.jsonl
- /tmp/telos-neg-substitution-control-final-build.jsonl
- /tmp/telos-neg-substitution-control-unit.log
- /tmp/telos-neg-substitution-control-integration.log

Qualified scope: canonical type and row substitution recursion, local
memo admission and selected proof consumers. Legacy formation recovery
remains in compatibility reconstruction. Scoped lambda traversal,
internal pack projection and application, surface row splicing,
canonical formation internals, cold free-parameter summary computation,
standalone rigid comparison and structural fingerprinting remain
separate control boundaries. Controlled traversal avoids computing the
unmetered free-parameter summary; cache representation and controlled
traversal costs have not been benchmarked. The next slice should
integrate the existing scoped-lambda traversal with the canonical
substitution control rather than opening a separate allowance.


## REL-GAP-05 — controlled scoped lambda substitution

Continuation baseline `d1847940e` (including `c963a98bb`) plus
shared worktree changes, 2026-12-15. Arena-level free-type lambda
specialization now shares canonical substitution resource control
across binder metadata, nested scoped nodes, static/projection
argument lanes, pack remainders, records and surface signatures.
Captured canonical free types and canonical row projections re-enter
the controlled compatibility reconstruction policy with absolute
depth and peak-depth continuity. Bound coordinates and binder
metadata remain unchanged; completed child interning is not rolled
back when an enclosing specialization stops.

New unit witness:

- `types::substitution::analysis_map_tests::controlled_lambda_substitution_preserves_capture_and_enclosing_depth`

The witness checks nested binders, canonical tuple capture, each
insufficient step allowance, absolute-depth exhaustion across the
two representations, compatibility identity and pre-cancellation.

### Executable qualification

- Initial debug build failed at the scoped record-row projection
  call site (incorrect argument placement); corrected without
  modifying existing test assertions.
- Fresh corrected debug library/integration build passed (38.45s).
- Expanded unit selection: 190/190 passed (1.06s), including all
  previous selected units, the new witness, and the existing
  record-fields lambda application test.
- Expanded integration selection: 207/208 passed (99.77s), including
  the previous 188-test passing selection and 20 additional
  lambda/capture tests.
- One failing existing test:
  `semantic::foundations::type_annotations::pack_type_remainder_constraints_substitute_through_type_lambdas`.
  The failure is an unresolved proper `Pack` type at annotation
  resolution (line 3237), before lambda substitution executes.
  Independently reproduced the identical diagnostic and exit 101
  on the retained pre-slice executable
  `semantic-72f7307cefbaa030` and the new executable
  `semantic-bbfc585e5feedf0d`, using the same shared worktree.
  No claim of isolated historical source/environment reproduction.
  The test and Pack semantics are left unchanged.
- Targeted diff checks passed. No isolated-checkout, full-suite,
  Rustdoc or performance-feature qualification is claimed.

Receipts:

- /tmp/telos-neg-lambda-control-build.jsonl
- /tmp/telos-neg-lambda-control-final-build.jsonl
- /tmp/telos-neg-lambda-control-unit.log
- /tmp/telos-neg-lambda-control-integration.log
- /tmp/telos-neg-lambda-baseline-pack.log
- /tmp/telos-neg-lambda-current-pack.log

Qualified scope: scoped free-type substitution traversal and canonical
capture control, with the baseline-reproduced Pack annotation exception
above. Scoped beta reduction, partial application, internal pack
projection and canonical application/formation, row splicing, structural
hashing, standalone comparisons and session-level discovery refresh
remain outstanding. No full semantic formation or performance closure
is claimed. The next implementation target is internal pack projection
and application control, including scoped beta reduction.


## REL-GAP-05 — controlled lane projection and pack composition

Continuation baseline `358139474` plus shared worktree changes,
2026-12-15. Closed positional/labeled pack formation and projection
charge examined lane elements and retained element validation.
Complete projection shares its allowance with both lane operations.
Recursive pack concatenation charges segment flattening, normalized
segment visits, concrete element collection, kind validation and
duplicate-label detection. ControlledPackError separates formation
errors from operational stops. Canonical substitution and directional
matching use these controlled kernels; compatibility callers retain
their existing formation results and unbounded policy.

New unit witnesses:

- `types::store::tests::controlled_pack_projection_charges_filtering_and_validation`
- `types::store::tests::controlled_pack_concat_distinguishes_recursive_flattening_and_duplicates`
- `impls::completeness_tests::directional_pack_projection_stop_cannot_become_candidate_mismatch`

The witnesses cover closed mixed lanes, rejection of open lanes,
cancellation, recursive concatenation, absolute depth, duplicate
labels, and interruption at every insufficient step allowance in
the selected fixtures. The matching witness verifies that interrupted
lane projection cannot certify a candidate mismatch.

### Executable qualification

- Initial debug build passed (2m 14s).
- Final debug build passed (2m 23s including Cargo lock contention).
- Unit selection: 193/193 passed (1.23s).
- Integration selection: 211/212 passed (74.66s), including four
  additional pack/lane tests and the prior 208-test selection.
- The sole failing integration remains the baseline-reproduced
  `pack_type_remainder_constraints_substitute_through_type_lambdas`
  with unresolved proper `Pack` at annotation resolution, before
  substitution. The unchanged test was retained in the selection.
- Targeted diff checks passed. Shared worktree qualification only;
  no full-suite, isolated checkout, Rustdoc or performance claim.

Receipts:

- /tmp/telos-neg-pack-control-build.jsonl
- /tmp/telos-neg-pack-control-final-build.jsonl
- /tmp/telos-neg-pack-control-unit.log
- /tmp/telos-neg-pack-control-integration.log

The concurrent Range changes in store.rs are excluded from the
commit and retained in the live worktree. Closed lane projection,
closed lane validation and recursive pack concatenation are qualified
within the above selection. Open-lane formation, proper rest-pack
projection, Tuple/Pack/callable assembly, application validation,
scoped beta reduction and partial application, projection normalization
outside these consumers, and structural hashing remain outstanding.
