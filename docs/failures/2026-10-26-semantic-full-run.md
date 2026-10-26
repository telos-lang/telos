# Semantic test failures: full run, 2026-10-26

Ledger entry for one run of `cargo test -p phalcom-semantic --test semantic`. Index and conventions: [README](README.md).

## Summary

| Field | Value |
|---|---|
| Commit under test | `e99a1d89c` through `4c04be9d5` (four commits on `main`, made in this session) on top of `cb6f3bf6b` |
| Command | `cargo test -p phalcom-semantic --test semantic -- --skip ordinary_float_horner_expression_is_stack_safe_without_realization` |
| Result | 2278 passed, 50 failed, 23 ignored, 1 filtered out |
| Skipped test | `ordinary_float_horner_expression_is_stack_safe_without_realization` aborts the whole test process with a stack overflow (see [F-002](README.md)) |
| Baseline | Pre-session HEAD `cb6f3bf6b` in a detached worktree, same command. Pending at time of writing; see *Baseline status* below |
| Status | Open. No failure is triaged to a root cause yet |

## Baseline status

The baseline run was stopped before it finished, at the user's request. Partial result: 34 of the 50 failures were reached and fail identically at `cb6f3bf6b` (pre-existing). The baseline run reached 1951 passing tests and no test that passes at baseline fails in the current tree. The remaining 16 failures were not reached. Their baseline status is unknown. Two earlier attempts are discarded. One was interrupted by SIGINT before it finished. The other built into the main tree's `target/` directory, so it is not certain which code it tested.

## Groups

Each failure is assigned to one group by the symptom in its first panic message. Groups are a triage aid, not root-cause claims. The hypothesis column is unverified.

| Group | Theme | Count | Hypothesis (unverified) |
|---|---|---|---|
| G1 | Canonical Universe baseline | 7 | Messages name Universe declarations that the canonical baseline does not resolve or mark correctly (`Unit`, `CompletionSource`, `SecureRandom`, `Pack` native marking). Either the live `packages/universe` source drifted from what these tests expect, or the Universe root identity gap (F-001) reaches the canonical baseline. Unverified. |
| G2 | Evidence status and causal invalidity | 12 | Expressions publish `Established` or `Assumed` where tests expect the opposite, or `Unknown(SuppressedByInvalidCause)` where a known type is expected. Points at propagation of authority or causal invalidity through aggregates and expansions. Unverified. |
| G3 | Diagnostics missing or unexpected | 10 | Expected diagnostics are not emitted (existential escape, row conflict, class-from-data inheritance), or unexpected errors appear (`AssociatedMemberMissing`, generic pack and flow errors). Emission on row, existential, and associated-member paths. Unverified. |
| G4 | Loop and flow binding state | 4 | Bindings written inside loops are not established after the loop, and `while` in static control reports `AmbiguousExpressionSite`. Points at loop fixpoint and static control lowering. Unverified. |
| G5 | Static Pack, sequence and pattern values | 5 | Materialized static values (Pack storage, sequences, rest bindings, HKT list results) differ from the expected shape. Unverified. |
| G6 | Trait defaults, conformance and invalidation | 4 | Trait default dependencies include unexpected declarations, and incremental edits do not invalidate derived conformance or indexer selection. Unverified. |
| G7 | Import identity and workspace indexing | 8 | Imported bindings and aliases resolve to the wrong origin, or the dual identity of `Bar.make()` and `Bar.new()` diverges. Points at module-session import products and alias identity. Unverified. |

## G1: Canonical Universe baseline (7)

| Test | Location | First panic message | Baseline |
|---|---|---|---|
| `capabilities::generics::universe_future_preserves_payload_types_through_async_map_then_and_await` | `tests/semantic/capabilities/generics.rs:575:70` | cs must retain a formal type | pre-existing (fails at cb6f3bf6b, partial run) |
| `capabilities::generics::universe_future_rejects_incompatible_settlement_chaining_and_recovery` | `tests/semantic/capabilities/generics.rs:616:9` | cs.tryResolve("wrong") must be rejected, diagnostics: {ModuleId { project: Universe, path: <root> }: [SemanticDiagnostic { code: AnnotationU | pre-existing (fails at cb6f3bf6b, partial run) |
| `capabilities::traits::source_universe_integer_constants_and_trait_defaults_publish_to_clients` | `phalcom-semantic/src/session.rs:123:33` | failed to symbolically link canonical Universe semantic baseline: module universe:random does not export 'SecureRandom' | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::expression_engine::test_block_and_control_flow_typing` | `tests/semantic/foundations/expression_engine.rs:88:5` | expected no errors, got: [SemanticDiagnostic { code: AnnotationUnresolved, severity: Error, message: "unresolved type `Unit`", primary: Sema | pre-existing (fails at cb6f3bf6b, partial run) |
| `integration::native_conformance::test_native_surface_conformance` | `tests/semantic/integration/native_conformance.rs:24:5` | assertion `left == right` failed: Native surface conformance failed: ["Pack: canonical source declaration is not marked native", "Pack: sour | unreached (baseline run stopped) |
| `integration::source_index::published_module_body_analysis_attaches_bindings_through_source_index` | `tests/semantic/integration/source_index.rs:1330:13` | published module-body analysis; callables=[(CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: <roo | unreached (baseline run stopped) |
| `integration::source_index::universe_numbers_runtime_binding_attaches_to_its_module_source_site` | `tests/semantic/integration/source_index.rs:1393:10` | published numbers module-body analysis | unreached (baseline run stopped) |

## G2: Evidence status and causal invalidity (12)

| Test | Location | First panic message | Baseline |
|---|---|---|---|
| `capabilities::authority::annotation_diagnostic_root_cause_marks_binding_without_erasing_value` | `tests/semantic/capabilities/authority.rs:767:5` | assertion failed: matches!(x.causal_invalidity, | pre-existing (fails at cb6f3bf6b, partial run) |
| `capabilities::structural::contextual_product_components_propagate_to_nested_literals` | `tests/semantic/capabilities/structural.rs:175:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::bidirectional_calls::test_bidirectional_empty_collections` | `tests/semantic/foundations/bidirectional_calls.rs:104:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::authority_boundaries::contextual_empty_list_inherits_expected_contract_authority` | `tests/semantic/foundations/authority_boundaries.rs:203:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::expression_composition::assumed_expansion_weakens_aggregate` | `tests/semantic/foundations/expression_composition.rs:636:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::expression_composition::assumed_list_element_weakens_aggregate` | `tests/semantic/foundations/expression_composition.rs:67:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::expression_composition::list_unknown_element_does_not_disappear` | `tests/semantic/foundations/expression_composition.rs:50:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::expression_composition::map_expansion_does_not_fabricate_record_row` | `tests/semantic/foundations/expression_composition.rs:619:5` | assertion failed: matches!(fixture.binding(run, "result").current, TypeKnowledge::Unknown(_)) | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::expression_composition::unknown_expansions_do_not_disappear` | `tests/semantic/foundations/expression_composition.rs:657:9` | assertion `left == right` failed: [*missing, 1] | pre-existing (fails at cb6f3bf6b, partial run) |
| `golden::golden_07_unknown_authority` | `tests/semantic/golden/mod.rs:246:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
| `integration::advisory::analysis::binding_attachment_incident_does_not_hide_expression_attachment` | `tests/semantic/integration/advisory_analysis.rs:241:5` | fixture should retain binding attachment incident | unreached (baseline run stopped) |
| `integration::advisory::analysis::formal_projection_preserves_causal_invalidity_and_binding_contracts` | `tests/semantic/integration/advisory_analysis.rs:230:5` | assertion failed: matches!(y_site.causal_invalidity, | unreached (baseline run stopped) |

## G3: Diagnostics missing or unexpected (10)

| Test | Location | First panic message | Baseline |
|---|---|---|---|
| `adts::data_declarations::class_cannot_inherit_from_data_incremental` | `tests/semantic/adts/data_declarations.rs:1373:60` | diagnostics expected in update 2 | pre-existing (fails at cb6f3bf6b, partial run) |
| `adts::existentials::structural_wrapper_cannot_hide_local_existential_escape` | `tests/semantic/support/fixture.rs:412:9` | assertion `left == right` failed: unexpected type.existential.escape diagnostics | pre-existing (fails at cb6f3bf6b, partial run) |
| `advanced::integration_matrix::test_matrix_1_record_row_subtyping_and_unification` | `tests/semantic/advanced/integration_matrix.rs:61:5` | Record width subtyping must succeed for read-only fields | pre-existing (fails at cb6f3bf6b, partial run) |
| `capabilities::flow_branches::bare_generic_type_tests_preserve_applied_facts_through_branch_and_loop_joins` | `tests/semantic/support/fixture.rs:400:9` | unexpected semantic errors: [ | pre-existing (fails at cb6f3bf6b, partial run) |
| `capabilities::generic_associated_constraints::infer_generic_method_call_with_associated_specialization` | `tests/semantic/capabilities/generic_associated_constraints.rs:321:5` | expected 0 diagnostics, got: [SemanticDiagnostic { code: AssociatedMemberMissing, severity: Error, message: "no variant matching `nil` in ex | pre-existing (fails at cb6f3bf6b, partial run) |
| `capabilities::generics::generic_pack_query_constructor_preserves_abstract_field_lane` | `tests/semantic/support/fixture.rs:400:9` | unexpected semantic errors: [ | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::expression_composition::incompatible_open_record_expansions_have_explicit_diagnostic` | `tests/semantic/foundations/expression_composition.rs:598:5` | incompatible open tails must be invalid: ExpressionAnalysis { | pre-existing (fails at cb6f3bf6b, partial run) |
| `integration::metadata::legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains` | `tests/semantic/integration/metadata.rs:1571:9` | assertion failed: matches!(exporter.export_type_form(record), | unreached (baseline run stopped) |
| `integration::record_row_polymorphism::repeated_row_parameter_conflict_is_rejected` | `tests/semantic/support/fixture.rs:412:9` | assertion `left == right` failed: unexpected type.record.row_inference_conflict diagnostics | unreached (baseline run stopped) |
| `integration::record_row_polymorphism::row_conflict_message_does_not_expose_solver_variables` | `tests/semantic/integration/record_row_polymorphism.rs:283:10` | row conflict diagnostic | unreached (baseline run stopped) |

## G4: Loop and flow binding state (4)

| Test | Location | First panic message | Baseline |
|---|---|---|---|
| `capabilities::flow_loops::field_mutation_through_loop_preserves_contract` | `tests/semantic/support/fixture.rs:334:9` | assertion `left == right` failed: binding `count` should be established: BindingState { | pre-existing (fails at cb6f3bf6b, partial run) |
| `capabilities::flow_loops::loop_fixpoint_preserves_mutated_integer_and_abrupt_edges` | `tests/semantic/support/fixture.rs:334:9` | assertion `left == right` failed: binding `total` should be established: BindingState { | pre-existing (fails at cb6f3bf6b, partial run) |
| `integration::phase_evidence::loop_control_error_reads_match_materialized_trap_paths` | `tests/semantic/integration/phase_evidence.rs:869:5` | assertion `left == right` failed: each for loop has its own canonical Error read | unreached (baseline run stopped) |
| `integration::static_definition_bodies::static_while_uses_loop_control_work_and_rejects_while_true_as_static_control` | `tests/semantic/integration/static_definition_bodies.rs:876:13` | WhileShort should reduce, got Invalid(AmbiguousExpressionSite { start: 1077, end: 1083 }) | unreached (baseline run stopped) |

## G5: Static Pack, sequence and pattern values (5)

| Test | Location | First panic message | Baseline |
|---|---|---|---|
| `capabilities::generics::higher_kinded_parameter_infers_list_constructor_and_element` | `tests/semantic/capabilities/generics.rs:469:59` | HKT result | pre-existing (fails at cb6f3bf6b, partial run) |
| `capabilities::patterns::collection_and_destructure_facts_preserve_element_shapes` | `tests/semantic/capabilities/patterns.rs:108:52` | rest binding type | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::static_values_pack::static_pack_storage_slicing_and_equality` | `tests/semantic/foundations/static_values_pack.rs:162:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
| `foundations::static_values_sequence::static_sequence_materialization_is_recursive_and_truthfully_deferred` | `tests/semantic/foundations/static_values_sequence.rs:232:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
| `incremental::pack_types::mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract` | `tests/semantic/incremental/pack_types.rs:359:5` | assertion `left != right` failed: Map constructor changes must invalidate the dependent Pack contract | pre-existing (fails at cb6f3bf6b, partial run) |

## G6: Trait defaults, conformance and invalidation (4)

| Test | Location | First panic message | Baseline |
|---|---|---|---|
| `capabilities::traits::trait_default_replays_external_nominal_callable_dependencies` | `tests/semantic/capabilities/traits.rs:2430:5` | assertion failed: !analysis.semantic_dependencies.iter().any(\|dependency\| | pre-existing (fails at cb6f3bf6b, partial run) |
| `capabilities::traits::trait_defaults_reject_unknown_members_storage_and_super_without_concrete_capabilities` | `tests/semantic/capabilities/traits.rs:2376:9` | assertion `left == right` failed: unknown must depend only on its trait contract surface | pre-existing (fails at cb6f3bf6b, partial run) |
| `impls::bodies::class_indexer_match_publishes_callable_body_and_proven_resolution` | `tests/semantic/impls/bodies.rs:320:5` | assertion `left == right` failed: the indexer body should be selected for source-body replay | pre-existing (fails at cb6f3bf6b, partial run) |
| `incremental::derived_conformance::trait_contract_edit_invalidates_derived_evidence` | `tests/semantic/incremental/derived_conformance.rs:834:5` | editing Stream trait contract to require Bound on Element should invalidate derived conformance when Int does not conform to Bound; diags: { | pre-existing (fails at cb6f3bf6b, partial run) |

## G7: Import identity and workspace indexing (8)

| Test | Location | First panic message | Baseline |
|---|---|---|---|
| `incremental::workspace_indexing::alias_dual_relation` | `tests/semantic/incremental/workspace_indexing.rs:564:5` | assertion `left == right` failed: Bar.make() and Bar.new() | pre-existing (fails at cb6f3bf6b, partial run) |
| `incremental::workspace_indexing::imported_binding` | `tests/semantic/incremental/workspace_indexing.rs:341:5` | assertion `left == right` failed | pre-existing (fails at cb6f3bf6b, partial run) |
| `incremental::workspace_indexing::production_module_session_import_products_preserve_dual_identity` | `tests/semantic/incremental/workspace_indexing.rs:423:5` | assertion `left == right` failed | unreached (baseline run stopped) |
| `integration::imported_resolution::imported_alias_keeps_local_binding_and_separate_external_origin` | `tests/semantic/integration/imported_resolution.rs:86:5` | assertion `left == right` failed | unreached (baseline run stopped) |
| `integration::imported_resolution::imported_binding_use_resolves_to_exported_declaration_not_local_import_site` | `tests/semantic/integration/imported_resolution.rs:53:5` | assertion `left == right` failed | unreached (baseline run stopped) |
| `integration::imported_resolution::exported_global_and_top_level_binding_use_module_binding_target` | `tests/semantic/integration/imported_resolution.rs:1076:5` | assertion `left == right` failed | unreached (baseline run stopped) |
| `integration::imported_resolution::module_import_read_resolves_to_canonical_module_target` | `tests/semantic/integration/imported_resolution.rs:134:5` | assertion `left == right` failed | unreached (baseline run stopped) |
| `integration::workspace::alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms` | `tests/semantic/integration/workspace.rs:1318:5` | assertion `left == right` failed | unreached (baseline run stopped) |

## Reproduce one failure

Use the full module path. Short names match nothing with `--exact`.

```bash
cargo test -p phalcom-semantic --test semantic -- --exact semantic::adts::data_declarations::class_cannot_inherit_from_data_incremental
```

Three of the 50 were re-run one at a time before this ledger. Each reproduced the same panic. So the failures are deterministic, not ordering or thread flakiness.

## Caveats

- A stack overflow in `ordinary-expression-stack-regression` aborts the whole test binary. The run is only complete with that test skipped. Its status is recorded in F-002.
- The `ordinary_float_horner_expression_is_stack_safe_without_realization` test reproduced the overflow with my `session.rs` change reverted to HEAD, so it is not caused by the `session.rs` change.
- The `session.rs` change (F-005 fix) was checked against three of these failures. They fail the same way with `session.rs` reverted to HEAD, so that change does not cause them.

