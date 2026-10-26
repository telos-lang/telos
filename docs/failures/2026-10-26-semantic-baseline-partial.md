# Baseline run at `cb6f3bf6b`: partial record

**Purpose:** compare the 50 failures of the full semantic run against the pre-session HEAD (`cb6f3bf6b`).
**Status:** stopped early at the user's request. Partial result only.
**Index:** [README](README.md). Companion run file: [2026-10-26-semantic-full-run.md](2026-10-26-semantic-full-run.md).

## Setup

- Worktree: `scratchpad/baseline`, detached at `cb6f3bf6b`, created with `git worktree add --detach`.
- Command: `cargo test -j 4 -p phalcom-semantic --test semantic -- --skip ordinary_float_horner_expression_is_stack_safe_without_realization --test-threads=4`, run from the worktree with its own `target/` (the environment variable `CARGO_TARGET_DIR` unset).
- Skips F-002 for the same reason as the current-tree run.
- Machine: 8 logical cores; 4 jobs and 4 test threads per the user's CPU request.

## Attempts

| Attempt | Log (scratchpad) | Outcome | Used |
|---|---|---|---|
| 1 | `sem_baseline_test.log` | Run started with `CARGO_TARGET_DIR` set to the main tree's `target/`. Stopped at the user's CPU request via `pkill`. No summary. | No |
| 2 | `sem_baseline_j4.log` | Restarted with `-j 4` and `--test-threads=4`, still with the main tree's `target/`. Ended with `signal: 2, SIGINT`. The binary path shown is `/Users/altunhasanli/dev/phalcom/phalcom/target/debug/deps/semantic-2085c6b9219f9e57`, the main tree's. Which code it executed is not certain. Cause of the SIGINT is not established. | No |
| 3 | `sem_baseline_wt.log` | Own target dir (`scratchpad/baseline/target`), `-j 4`, `--test-threads=4`. Stopped at the user's request. | **Yes** |

Attempts 1 and 2 are discarded for the comparison. Their binary paths point at the main tree's build, so they cannot be used to claim anything about `cb6f3bf6b`.

## Result of attempt 3 (partial)

- Passed: 1951.
- Failed: 34.
- The run was stopped before the test binary finished. The full target runs 2351 tests (2278 passed, 50 failed, 23 ignored) with the skipped test filtered out. The run stopped after 1985 of them (1951 passed, 34 failed). The 16 tests in *Unreached* below did not run.

### Pre-existing (fail at `cb6f3bf6b`): 34

Every one of these is also in the 50-failure set of the current tree. Each is listed in `2026-10-26-semantic-full-run.md` with the same name.

- `adts::data_declarations::class_cannot_inherit_from_data_incremental`
- `adts::existentials::structural_wrapper_cannot_hide_local_existential_escape`
- `advanced::integration_matrix::test_matrix_1_record_row_subtyping_and_unification`
- `capabilities::authority::annotation_diagnostic_root_cause_marks_binding_without_erasing_value`
- `capabilities::flow_branches::bare_generic_type_tests_preserve_applied_facts_through_branch_and_loop_joins`
- `capabilities::flow_loops::field_mutation_through_loop_preserves_contract`
- `capabilities::flow_loops::loop_fixpoint_preserves_mutated_integer_and_abrupt_edges`
- `capabilities::generic_associated_constraints::infer_generic_method_call_with_associated_specialization`
- `capabilities::generics::generic_pack_query_constructor_preserves_abstract_field_lane`
- `capabilities::generics::higher_kinded_parameter_infers_list_constructor_and_element`
- `capabilities::generics::universe_future_preserves_payload_types_through_async_map_then_and_await`
- `capabilities::generics::universe_future_rejects_incompatible_settlement_chaining_and_recovery`
- `capabilities::patterns::collection_and_destructure_facts_preserve_element_shapes`
- `capabilities::structural::contextual_product_components_propagate_to_nested_literals`
- `capabilities::traits::source_universe_integer_constants_and_trait_defaults_publish_to_clients`
- `capabilities::traits::trait_default_replays_external_nominal_callable_dependencies`
- `capabilities::traits::trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities`
- `foundations::authority_boundaries::contextual_empty_list_inherits_expected_contract_authority`
- `foundations::bidirectional_calls::test_bidirectional_empty_collections`
- `foundations::expression_composition::assumed_expansion_weakens_aggregate`
- `foundations::expression_composition::assumed_list_element_weakens_aggregate`
- `foundations::expression_composition::incompatible_open_record_expansions_have_explicit_diagnostic`
- `foundations::expression_composition::list_unknown_element_does_not_disappear`
- `foundations::expression_composition::map_expansion_does_not_fabricate_record_row`
- `foundations::expression_composition::unknown_expansions_do_not_disappear`
- `foundations::expression_engine::test_block_and_control_flow_typing`
- `foundations::static_values_pack::static_pack_storage_slicing_and_equality`
- `foundations::static_values_sequence::static_sequence_materialization_is_recursive_and_truthfully_deferred`
- `golden::golden_07_unknown_authority`
- `impls::bodies::class_indexer_match_publishes_callable_body_and_proven_resolution`
- `incremental::derived_conformance::trait_contract_edit_invalidates_derived_evidence`
- `incremental::pack_types::mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract`
- `incremental::workspace_indexing::alias_dual_relation`
- `incremental::workspace_indexing::imported_binding`

### Unreached (status unknown): 16

These are in the 50-failure set but the baseline run stopped before reaching them.

- `incremental::workspace_indexing::production_module_session_import_products_preserve_dual_identity`
- `integration::advisory::analysis::binding_attachment_incident_does_not_hide_expression_attachment`
- `integration::advisory::analysis::formal_projection_preserves_causal_invalidity_and_binding_contracts`
- `integration::imported_resolution::exported_global_and_top_level_binding_use_module_binding_target`
- `integration::imported_resolution::imported_alias_keeps_local_binding_and_separate_external_origin`
- `integration::imported_resolution::imported_binding_use_resolves_to_exported_declaration_not_local_import_site`
- `integration::imported_resolution::module_import_read_resolves_to_canonical_module_target`
- `integration::metadata::legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains`
- `integration::native_conformance::test_native_surface_conformance`
- `integration::phase_evidence::loop_control_error_reads_match_materialized_trap_paths`
- `integration::record_row_polymorphism::repeated_row_parameter_conflict_is_rejected`
- `integration::record_row_polymorphism::row_conflict_message_does_not_expose_solver_variables`
- `integration::source_index::published_module_body_analysis_attaches_bindings_through_source_index`
- `integration::source_index::universe_numbers_runtime_binding_attaches_to_its_module_source_site`
- `integration::static_definition_bodies::static_while_uses_loop_control_work_and_rejects_while_true_as_static_control`
- `integration::workspace::alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms`

### Passing at baseline and failing in the current tree

None. Every current-tree failure that the baseline reached also fails at baseline. No current-tree failure passes at `cb6f3bf6b`.

### Failing at baseline and not in the current tree

None. The baseline failure set is a subset of the current one for the tests reached so far.

## Interpretation

- The 34 failures are not caused by this session's commits. The session's changes do not introduce them.
- The 16 unreached tests can still be pre-existing or new. The baseline run must finish, or these 16 must be run individually, before the claim covers the full 50.

## Finish the baseline

Option 1: the full run (about 16 minutes last time with 4 threads):

```bash
cd <repo>/scratchpad/baseline
cargo test -j 4 -p phalcom-semantic --test semantic -- --skip ordinary_float_horner_expression_is_stack_safe_without_realization --test-threads=4
```

Option 2: only the 16 unreached tests, each with `--exact` and its full path:

```bash
cd <repo>/scratchpad/baseline
cargo test -j 4 -p phalcom-semantic --test semantic -- --exact semantic::integration::imported_resolution::module_import_read_resolves_to_canonical_module_target --test-threads=1
```

Repeat per name. Option 2 is faster for 16 tests.

## Cleanup

The worktree is still registered in the repo:

```bash
git worktree remove --force <scratchpad>/baseline
```

Do this only after the baseline is finished or abandoned. The worktree has its own `target/` directory, which is large.

## Related

- Another worktree is registered on branch `feat/diag001-rich-diagnostics` at `/Users/altunhasanli/.codex/worktrees/diag001-rich-diagnostics`. It is not part of this session's work. Do not remove it.
