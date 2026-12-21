# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `89fa9338f45d5be29527602568db8453853e3abb`
- Recorder elapsed: **6,533.140 ms**
- Spans: **11602**
- Query metric rows: **921**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.callable_signatures` | 1 | 1,885.084 | 1,885.084 | 1,885.084 |
| `universe_artifact.section_validation` | 1 | 1,318.324 | 1,318.324 | 1,318.324 |
| `callable_body.checker` | 907 | 800.836 | 800.836 | 16.422 |
| `archon.toolchain_load.universe` | 1 | 2,226.798 | 706.275 | 2,226.798 |
| `semantic.update.conformances` | 1 | 362.166 | 362.166 | 362.166 |
| `callable_body.post_checker` | 907 | 324.421 | 324.421 | 3.306 |
| `universe_artifact.relocation` | 1 | 139.911 | 139.911 | 139.911 |
| `archon.command` | 1 | 6,531.868 | 79.906 | 6,531.868 |
| `semantic.update.snapshot_publication` | 1 | 77.388 | 77.388 | 77.388 |
| `package.capture.total` | 1 | 4,147.017 | 71.517 | 4,147.017 |
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 905.381 | 63.300 | 905.381 |
| `archon.toolchain_load.universe_digest` | 1 | 57.284 | 57.284 | 57.284 |
| `universe_artifact.container_validation` | 1 | 54.720 | 54.720 | 54.720 |
| `semantic.body_session.effective_signature_publication` | 649 | 43.724 | 43.724 | 14.809 |
| `package.executable_finalize` | 1 | 40.497 | 40.497 | 40.497 |
| `semantic.update.callable_bodies.downstream` | 1 | 38.053 | 38.053 | 38.053 |
| `source_discovery` | 1 | 35.695 | 35.695 | 35.695 |
| `callable_body.preparation` | 990 | 77.645 | 33.046 | 2.164 |
| `semantic.update.declaration_surfaces` | 1 | 31.724 | 31.724 | 31.724 |
| `callable_body.dependency_replay.session` | 391 | 31.089 | 31.089 | 0.446 |
| `semantic.body_session.witness_plans` | 2 | 29.391 | 29.391 | 21.108 |
| `callable_body.dependency_replay.query` | 990 | 25.519 | 25.519 | 0.460 |
| `semantic.update.callable_bodies.initial.convergence` | 1 | 538.205 | 24.735 | 538.205 |
| `package.query_freeze` | 1 | 22.781 | 22.781 | 22.781 |
| `semantic.body_session.revalidation` | 391 | 541.276 | 21.963 | 15.860 |
| `semantic.session_init` | 1 | 20.708 | 20.708 | 20.708 |
| `semantic.update.static_definitions` | 1 | 19.817 | 19.817 | 19.817 |
| `callable_body.reuse_validation` | 887 | 18.783 | 18.783 | 0.252 |
| `package.dependency_admission` | 1 | 17.210 | 17.210 | 17.210 |
| `callable_body.recompute_lifecycle` | 907 | 1,139.941 | 14.684 | 19.734 |
| `callable_body.fingerprint` | 990 | 13.398 | 13.398 | 0.076 |
| `semantic.update.total` | 1 | 3,940.023 | 11.928 | 3,940.023 |
| `callable_body.wake_roots` | 9 | 8.757 | 8.757 | 4.955 |
| `universe_artifact.file_read` | 1 | 7.567 | 7.567 | 7.567 |
| `package.dependency_fingerprints` | 1 | 7.045 | 7.045 | 7.045 |
| `semantic.update.dependency_graphs` | 1 | 6.946 | 6.946 | 6.946 |
| `semantic.update.declarations` | 1 | 6.062 | 6.062 | 6.062 |
| `semantic.update.structural_shards` | 1 | 5.818 | 5.818 | 5.818 |
| `semantic.update.diagnostics` | 1 | 5.333 | 5.333 | 5.333 |
| `link` | 1 | 5.085 | 5.085 | 5.085 |
| `callable_body.declaration_contract` | 496 | 4.990 | 4.990 | 0.048 |
| `callable_body.request` | 990 | 1,240.679 | 4.311 | 19.846 |
| `semantic.update.callable_bodies.initial.main` | 1 | 4.007 | 4.007 | 4.007 |
| `compilation` | 1 | 3,989.271 | 3.665 | 3,989.271 |
| `semantic.update.generic_headers` | 1 | 3.383 | 3.383 | 3.383 |
| `package.check` | 1 | 4,167.200 | 2.970 | 4,167.200 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 30.139 | 2.771 | 30.139 |
| `semantic.update.module_publication_prep` | 1 | 2.499 | 2.499 | 2.499 |
| `semantic.body_session.validation_publication` | 990 | 46.051 | 2.327 | 14.819 |
| `semantic.body_session.field_lifecycle` | 5 | 2.253 | 2.253 | 0.574 |
| `semantic.update.effects` | 1 | 1.724 | 1.724 | 1.724 |
| `semantic.update.module_initializers` | 1 | 1.687 | 1.687 | 1.687 |
| `semantic.body_session.witness_revalidation` | 56 | 53.751 | 1.428 | 5.353 |
| `semantic.body_session.generic_barrier` | 2 | 6.262 | 1.307 | 6.260 |
| `semantic.update.inputs` | 1 | 0.856 | 0.856 | 0.856 |
| `semantic.update.source_index` | 1 | 0.836 | 0.836 | 0.836 |
| `callable_body.contract_currentness` | 990 | 0.692 | 0.692 | 0.044 |
| `semantic.update.formal_projection` | 1 | 0.457 | 0.457 | 0.457 |
| `semantic.update.module_bindings` | 1 | 0.339 | 0.339 | 0.339 |
| `archon.project_discovery` | 2 | 0.284 | 0.284 | 0.211 |
| `archon.dependency_resolution` | 1 | 0.256 | 0.256 | 0.256 |
| `semantic.update.advisory` | 1 | 0.143 | 0.143 | 0.143 |
| `archon.toolchain_load.total` | 1 | 2,284.200 | 0.082 | 2,284.200 |
| `semantic.update.invalidation` | 1 | 0.045 | 0.045 | 0.045 |
| `archon.toolchain_load.definition` | 1 | 0.037 | 0.037 | 0.037 |
| `archon.root_action` | 1 | 4,167.221 | 0.022 | 4,167.221 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `semantic.update.module_bodies` | 1 | 47.913 | 0.002 | 47.913 |
| `semantic.update.callable_bodies.initial` | 1 | 1,477.734 | 0.001 | 1,477.734 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |
| `semantic.body_session.conformance_settlement` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **6,531.868 ms**
- Recorder time outside root spans: **1.272 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,327.431 | 9.973 |
| `callable_body` | 887 | 83 | 0 | 907 | 238 | 1,004.773 | 19.709 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 315.227 | 3.237 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 25.706 | 2.038 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 14.614 | 0.146 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 10.555 | 0.281 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 10.070 | 0.080 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 9.875 | 0.436 |
| `callable_definition` | 318 | 70 | 0 | 248 | 0 | 2.306 | 0.054 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.289 | 0.478 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.200 | 0.077 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 1.993 | 0.196 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 1.026 | 0.063 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.022 | 0.018 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.834 | 0.012 |
| `module_static_bindings` | 260 | 208 | 0 | 52 | 0 | 0.457 | 0.055 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.361 | 0.010 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.336 | 0.130 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.205 | 0.017 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.188 | 0.009 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.186 | 0.010 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.085 | 0.035 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.085 | 0.035 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.078 | 0.017 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.062 | 0.018 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.021 | 0.008 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 160.724 | 9.973 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 43 | 43 | 120.935 | 19.709 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 29 | 29 | 103.057 | 16.756 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 94.379 | 3.002 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 67 | 67 | 85.098 | 9.031 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 82.289 | 2.946 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 64 | 65 | 78.498 | 10.044 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 77.766 | 3.239 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 26 | 26 | 73.223 | 6.800 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 68.022 | 3.719 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 59.086 | 2.740 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 58.151 | 2.558 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 19 | 21 | 56.256 | 14.614 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 58 | 61 | 55.354 | 6.160 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 54.594 | 3.098 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 54.226 | 2.493 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 51.270 | 9.663 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 50.681 | 2.541 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 50.320 | 3.104 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 45.455 | 2.584 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 45.439 | 2.816 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 44 | 45 | 40.728 | 3.354 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 38.545 | 3.154 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 31 | 31 | 38.143 | 5.230 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 36.440 | 2.580 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 36.372 | 2.706 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 34.988 | 2.810 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 33.787 | 3.915 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 37 | 36 | 33.652 | 3.732 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 96 | 69 | 32.965 | 1.361 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 30.830 | 2.516 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 35 | 35 | 30.174 | 6.502 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 28.706 | 2.365 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 13 | 13 | 28.412 | 6.672 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 13 | 13 | 28.030 | 3.237 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 13 | 13 | 26.207 | 3.061 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 10 | 10 | 24.622 | 5.909 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 13 | 13 | 23.611 | 2.086 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 46 | 18 | 23.224 | 2.840 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: transform }` | `` | 20 | 10 | 23.143 | 2.529 |

## Counters

| Counter | Value |
|---|---:|
| `conformance_contributions_examined` | 184,109 |
| `type_store_intern_requests` | 151,957 |
| `type_store_intern_hits` | 146,350 |
| `flow_bindings_visited` | 24,099 |
| `type_normalization_calls` | 21,478 |
| `type_relation_memo_misses` | 19,114 |
| `type_relation_pairs_evaluated` | 19,114 |
| `type_relation_steps` | 19,114 |
| `flow_fixpoint_entries_visited` | 17,978 |
| `type_relation_subtype_checks` | 12,920 |
| `callable_body_query_dependency_replay_edges` | 12,023 |
| `callable_body_session_dependency_replay_edges` | 12,023 |
| `flow_fields_visited` | 10,994 |
| `semantic_db_undo_dependency_entries` | 8,886 |
| `conformance_bucket_reads` | 6,536 |
| `type_store_intern_misses` | 5,607 |
| `canonical_query.total_rows_examined` | 5,354 |
| `semantic_db_undo_dependency_forward_entries` | 5,354 |
| `semantic_db_undo_product_entries` | 5,354 |
| `semantic_db_undo_query_state_entries` | 5,354 |
| `semantic_db_undo_last_known_good_entries` | 5,297 |
| `type_substitution_nodes_visited` | 4,986 |
| `canonical_query.immutable_hits` | 4,008 |
| `flow_states_joined` | 3,725 |
| `semantic_db_undo_dependency_reverse_entries` | 3,532 |
| `flow_widen_bindings_visited` | 2,978 |
| `canonical_query.ready_eligible` | 2,973 |
| `canonical_query.rejected` | 2,192 |
| `relation_hit_assumption_hashes` | 2,153 |
| `flow_fixpoint_key_builds` | 2,010 |
| `flow_join_calls` | 1,827 |
| `type_relation_assignability_checks` | 1,488 |
| `canonical_query_rejected_unsupported_query_kind` | 1,294 |
| `generic_inference_solve_calls` | 1,163 |
| `generic_inference_constraints_visited` | 1,155 |
| `generic_conformance_proof_attempts` | 995 |
| `callable_body_declaration_contract_currentness_checks` | 990 |
| `callable_body_declaration_contract_observations` | 990 |
| `callable_body_fingerprint_calls` | 990 |
| `callable_body_fingerprint_initial_calls` | 990 |
| `callable_body_requests` | 990 |
| `generic_inference_constraints_generated` | 975 |
| `callable_body_recomputed` | 907 |
| `generic_conformance_proof_queries` | 887 |
| `canonical_query_rejected_negative_local_candidate_set` | 763 |
| `trait_surfaces_examined` | 686 |
| `generic_inference_sessions` | 591 |
| `flow_loop_probes` | 505 |
| `flow_widen_calls` | 500 |
| `callable_body_declaration_contract_acquisitions` | 496 |
| `flow_facts_visited` | 421 |
| `callable_body_initial_convergence_admissions` | 321 |
| `semantic_reverse_closure_nodes_visited` | 242 |
| `semantic_callable_body_downstream_pass_queries` | 238 |
| `semantic_reverse_closure_edges_considered` | 235 |
| `generic_inference_constraints_requeued` | 174 |
| `type_substitution_summary_computations` | 166 |
| `relation_scoped_cache_misses` | 128 |
| `type_substitution_nodes_rebuilt` | 110 |
| `semantic_reverse_closure_seeds` | 87 |
| `callable_body_direct_reuse` | 83 |
| `canonical_query_rejected_final_aggregate_mismatch` | 80 |
| `semantic_db_undo_module_key_entries` | 66 |
| `canonical_query_rejected_mutable_dependency` | 55 |
| `relation_scoped_cache_hits` | 49 |
| `type_substitution_summary_hits` | 5 |
| `callable_body_initial_convergence_rounds` | 4 |
| `generic_conformance_derived_proofs` | 3 |
| `type_substitution_subtrees_skipped` | 3 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 995 | 1,010 | 1.015 | 2 |
| `generic_inference_constraints_per_solve` | 1,163 | 2,094 | 1.801 | 7 |
