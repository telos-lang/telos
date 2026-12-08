# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `0fb5d3f94e6b8893c5060e3d05cc7f8c5f536072`
- Recorder elapsed: **9,899.560 ms**
- Spans: **5703**
- Query metric rows: **921**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.callable_bodies.initial.convergence` | 1 | 3,307.741 | 3,307.741 | 3,307.741 |
| `semantic.update.callable_signatures` | 1 | 2,106.875 | 2,106.875 | 2,106.875 |
| `semantic.callable_signature_snapshot` | 391 | 2,004.553 | 2,004.553 | 10.703 |
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 1,476.894 | 1,476.894 | 1,476.894 |
| `universe_artifact.section_validation` | 1 | 1,294.716 | 1,294.716 | 1,294.716 |
| `callable_body.recompute_lifecycle` | 907 | 1,277.059 | 1,277.059 | 17.740 |
| `archon.toolchain_load.universe` | 1 | 2,112.940 | 611.779 | 2,112.940 |
| `semantic.update.conformances` | 1 | 289.498 | 289.498 | 289.498 |
| `universe_artifact.relocation` | 1 | 141.222 | 141.222 | 141.222 |
| `callable_body.preparation` | 990 | 89.898 | 89.898 | 0.866 |
| `package.capture.total` | 1 | 7,649.425 | 88.842 | 7,649.425 |
| `semantic.update.snapshot_publication` | 1 | 78.120 | 78.120 | 78.120 |
| `archon.toolchain_load.universe_digest` | 1 | 65.999 | 65.999 | 65.999 |
| `universe_artifact.container_validation` | 1 | 56.697 | 56.697 | 56.697 |
| `archon.command` | 1 | 9,899.215 | 52.865 | 9,899.215 |
| `package.executable_finalize` | 1 | 43.988 | 43.988 | 43.988 |
| `semantic.update.callable_bodies.downstream` | 1 | 38.892 | 38.892 | 38.892 |
| `semantic.update.declaration_surfaces` | 1 | 31.430 | 31.430 | 31.430 |
| `source_discovery` | 1 | 29.842 | 29.842 | 29.842 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 28.325 | 28.325 | 28.325 |
| `package.query_freeze` | 1 | 22.513 | 22.513 | 22.513 |
| `callable_body.reuse_validation` | 887 | 22.216 | 22.216 | 0.322 |
| `semantic.update.static_definitions` | 1 | 20.494 | 20.494 | 20.494 |
| `semantic.session_init` | 1 | 18.802 | 18.802 | 18.802 |
| `callable_body.fingerprint` | 990 | 17.777 | 17.777 | 0.086 |
| `package.dependency_admission` | 1 | 13.507 | 13.507 | 13.507 |
| `semantic.update.total` | 1 | 7,430.672 | 12.362 | 7,430.672 |
| `universe_artifact.file_read` | 1 | 8.526 | 8.526 | 8.526 |
| `package.dependency_fingerprints` | 1 | 7.016 | 7.016 | 7.016 |
| `semantic.update.dependency_graphs` | 1 | 6.795 | 6.795 | 6.795 |
| `callable_body.declaration_contract` | 1486 | 6.166 | 6.166 | 0.089 |
| `semantic.update.declarations` | 1 | 5.943 | 5.943 | 5.943 |
| `semantic.update.structural_shards` | 1 | 5.761 | 5.761 | 5.761 |
| `semantic.update.diagnostics` | 1 | 5.282 | 5.282 | 5.282 |
| `link` | 1 | 4.325 | 4.325 | 4.325 |
| `semantic.update.callable_bodies.initial.main` | 1 | 3.832 | 3.832 | 3.832 |
| `compilation` | 1 | 7,482.410 | 3.426 | 7,482.410 |
| `package.check` | 1 | 7,666.139 | 3.206 | 7,666.139 |
| `semantic.update.effects` | 1 | 3.132 | 3.132 | 3.132 |
| `semantic.update.module_publication_prep` | 1 | 2.489 | 2.489 | 2.489 |
| `semantic.update.generic_headers` | 1 | 2.162 | 2.162 | 2.162 |
| `semantic.update.module_initializers` | 1 | 1.847 | 1.847 | 1.847 |
| `semantic.update.source_index` | 1 | 0.904 | 0.904 | 0.904 |
| `semantic.update.inputs` | 1 | 0.879 | 0.879 | 0.879 |
| `archon.project_discovery` | 2 | 0.731 | 0.731 | 0.491 |
| `semantic.update.formal_projection` | 1 | 0.430 | 0.430 | 0.430 |
| `semantic.update.module_bindings` | 1 | 0.345 | 0.345 | 0.345 |
| `archon.dependency_resolution` | 1 | 0.226 | 0.226 | 0.226 |
| `archon.toolchain_load.definition` | 1 | 0.215 | 0.215 | 0.215 |
| `semantic.update.advisory` | 1 | 0.188 | 0.188 | 0.188 |
| `archon.toolchain_load.total` | 1 | 2,179.235 | 0.080 | 2,179.235 |
| `semantic.update.invalidation` | 1 | 0.046 | 0.046 | 0.046 |
| `archon.root_action` | 1 | 7,666.159 | 0.020 | 7,666.159 |
| `semantic.update.callable_bodies.initial` | 1 | 4,816.796 | 0.004 | 4,816.796 |
| `semantic.update.module_bodies` | 1 | 48.857 | 0.002 | 48.857 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **9,899.215 ms**
- Recorder time outside root spans: **0.345 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,401.549 | 16.914 |
| `callable_body` | 887 | 83 | 0 | 907 | 238 | 1,138.677 | 17.723 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 418.190 | 22.515 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 28.208 | 2.391 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 16.494 | 0.217 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 11.651 | 0.314 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 10.927 | 0.579 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 9.850 | 0.293 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 2.454 | 0.065 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.347 | 0.469 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.294 | 0.070 |
| `callable_definition` | 318 | 70 | 0 | 248 | 0 | 2.155 | 0.113 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.047 | 0.031 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 0.970 | 0.015 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.864 | 0.018 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.646 | 0.200 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.418 | 0.174 |
| `module_static_bindings` | 260 | 208 | 0 | 52 | 0 | 0.284 | 0.012 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.200 | 0.010 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.195 | 0.010 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.186 | 0.008 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.073 | 0.032 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.059 | 0.016 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.057 | 0.022 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.050 | 0.013 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.016 | 0.005 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 134.180 | 3.231 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 129.906 | 16.914 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 29 | 29 | 118.568 | 17.723 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 67 | 67 | 106.832 | 11.436 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 43 | 43 | 98.666 | 10.918 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 8 | 8 | 98.048 | 22.515 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 95.348 | 3.286 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 64 | 65 | 92.824 | 11.825 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 90.442 | 10.874 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 85.952 | 3.517 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 26 | 26 | 85.722 | 7.142 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 58 | 61 | 69.676 | 7.324 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 19 | 21 | 67.071 | 16.993 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 59.814 | 2.658 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 59.763 | 4.035 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 96 | 69 | 59.149 | 2.305 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 57.666 | 2.833 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 55.134 | 2.596 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 52.679 | 2.695 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 52.337 | 3.420 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 48.949 | 3.014 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 44 | 45 | 46.202 | 5.003 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 44.106 | 3.863 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 31 | 31 | 44.073 | 6.127 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 42.638 | 2.676 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 38.198 | 2.752 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 37.903 | 2.682 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 36.698 | 3.173 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 34.309 | 3.155 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 13 | 13 | 34.187 | 9.634 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 33.566 | 3.693 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 33.371 | 2.484 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 37 | 36 | 31.183 | 4.481 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 29.842 | 2.531 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 35 | 35 | 28.027 | 3.365 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 13 | 13 | 27.969 | 2.772 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 13 | 13 | 27.587 | 2.585 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 46 | 18 | 26.665 | 3.804 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 38 | 13 | 26.582 | 3.359 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 33 | 11 | 26.061 | 3.622 |

## Counters

| Counter | Value |
|---|---:|
| `callable_signature_snapshot_entries` | 1,535,848 |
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
| `callable_signature_snapshots` | 391 |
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
| `generic_conformance_derived_proofs` | 3 |
| `type_substitution_subtrees_skipped` | 3 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 995 | 1,010 | 1.015 | 2 |
| `generic_inference_constraints_per_solve` | 1,163 | 2,094 | 1.801 | 7 |

