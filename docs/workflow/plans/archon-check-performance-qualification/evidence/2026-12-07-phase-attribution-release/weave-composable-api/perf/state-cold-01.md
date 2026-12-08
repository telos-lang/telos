# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **26,587.884 ms**
- Spans: **24**
- Query metric rows: **1025**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `compilation` | 1 | 12,424.161 | 12,424.161 | 12,424.161 |
| `package.incremental_graph` | 1 | 11,840.340 | 11,840.340 | 11,840.340 |
| `universe_artifact.section_validation` | 1 | 1,238.428 | 1,238.428 | 1,238.428 |
| `archon.toolchain_load.universe` | 1 | 1,956.307 | 538.310 | 1,956.307 |
| `universe_artifact.relocation` | 1 | 122.686 | 122.686 | 122.686 |
| `archon.command` | 1 | 26,587.877 | 95.010 | 26,587.877 |
| `package.check` | 1 | 24,480.192 | 82.512 | 24,480.192 |
| `package.capture.total` | 1 | 24,383.908 | 57.581 | 24,383.908 |
| `archon.toolchain_load.universe_digest` | 1 | 55.489 | 55.489 | 55.489 |
| `universe_artifact.container_validation` | 1 | 49.715 | 49.715 | 49.715 |
| `source_discovery` | 1 | 24.759 | 24.759 | 24.759 |
| `package.query_freeze` | 1 | 24.022 | 24.022 | 24.022 |
| `package.dependency_admission` | 1 | 13.768 | 13.768 | 13.768 |
| `package.dependency_fingerprints` | 1 | 7.926 | 7.926 | 7.926 |
| `universe_artifact.file_read` | 1 | 7.168 | 7.168 | 7.168 |
| `package.documentation` | 1 | 5.118 | 5.118 | 5.118 |
| `archon.project_discovery` | 2 | 0.547 | 0.547 | 0.478 |
| `archon.dependency_resolution` | 1 | 0.152 | 0.152 | 0.152 |
| `archon.toolchain_load.total` | 1 | 2,011.959 | 0.086 | 2,011.959 |
| `archon.toolchain_load.definition` | 1 | 0.077 | 0.077 | 0.077 |
| `archon.root_action` | 1 | 24,480.208 | 0.016 | 24,480.208 |
| `package.graph_realization` | 1 | 0.004 | 0.004 | 0.004 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **26,587.877 ms**
- Recorder time outside root spans: **0.007 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1460 | 49 | 0 | 1514 | 845 | 1,729.574 | 18.042 |
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,246.023 | 17.156 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 300.663 | 3.098 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 24.839 | 1.988 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 13.420 | 0.130 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 9.801 | 0.504 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 9.652 | 0.148 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 9.385 | 0.242 |
| `source_formal_attachment` | 721 | 0 | 0 | 721 | 0 | 8.878 | 0.202 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 2.269 | 0.054 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.234 | 0.464 |
| `callable_definition` | 421 | 173 | 0 | 248 | 0 | 1.946 | 0.028 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 1.921 | 0.050 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.119 | 0.025 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 0.936 | 0.013 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.804 | 0.011 |
| `source_structure` | 52 | 0 | 0 | 52 | 0 | 0.636 | 0.037 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.520 | 0.199 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.358 | 0.011 |
| `module_static_bindings` | 208 | 156 | 0 | 52 | 0 | 0.278 | 0.014 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.196 | 0.012 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.185 | 0.011 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.183 | 0.008 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.103 | 0.062 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.065 | 0.022 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.053 | 0.013 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.030 | 0.008 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.022 | 0.012 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 46 | 46 | 168.215 | 18.042 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 106 | 107 | 135.606 | 10.417 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 71 | 71 | 133.626 | 9.417 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 123.533 | 2.654 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 93 | 93 | 122.913 | 7.712 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 42 | 42 | 110.757 | 6.130 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 99 | 102 | 105.858 | 6.331 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 90.365 | 17.156 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 31 | 33 | 89.615 | 14.273 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 85.373 | 13.797 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 82.441 | 2.409 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 76.602 | 2.463 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 73 | 74 | 74.538 | 3.379 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 56 | 56 | 66.032 | 5.689 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 65.871 | 3.945 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 71 | 70 | 64.070 | 3.937 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 77 | 79 | 57.544 | 1.353 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 52.794 | 2.565 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 51.680 | 1.970 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 49.441 | 2.025 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 46.276 | 2.841 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 45.004 | 2.592 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 24 | 24 | 44.283 | 6.505 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 62 | 62 | 44.138 | 2.872 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 43.497 | 2.585 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 56 | 56 | 43.366 | 2.647 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 53 | 59 | 43.209 | 2.496 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 39.846 | 2.206 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 23 | 25 | 38.119 | 6.146 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 37.350 | 2.850 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 35.018 | 3.098 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 34.784 | 2.397 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 51 | 57 | 34.239 | 5.605 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 45 | 48 | 34.164 | 2.843 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 16 | 16 | 33.411 | 5.184 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 32.701 | 1.958 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 32.172 | 2.722 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 30.028 | 2.660 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 29.733 | 2.108 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 57 | 28.402 | 2.551 |

## Counters

| Counter | Value |
|---|---:|
| `conformance_contributions_examined` | 276,836 |
| `type_store_intern_requests` | 189,580 |
| `type_store_intern_hits` | 183,973 |
| `flow_bindings_visited` | 37,810 |
| `type_normalization_calls` | 31,120 |
| `type_relation_memo_misses` | 29,863 |
| `type_relation_pairs_evaluated` | 29,863 |
| `type_relation_steps` | 29,863 |
| `flow_fixpoint_entries_visited` | 28,176 |
| `type_relation_subtype_checks` | 19,965 |
| `flow_fields_visited` | 17,618 |
| `semantic_db_undo_dependency_entries` | 9,711 |
| `conformance_bucket_reads` | 9,448 |
| `type_substitution_nodes_visited` | 6,896 |
| `canonical_query.total_rows_examined` | 6,127 |
| `semantic_db_undo_dependency_forward_entries` | 6,127 |
| `semantic_db_undo_product_entries` | 6,127 |
| `semantic_db_undo_query_state_entries` | 6,127 |
| `semantic_db_undo_last_known_good_entries` | 6,070 |
| `flow_states_joined` | 5,907 |
| `type_store_intern_misses` | 5,607 |
| `flow_widen_bindings_visited` | 4,613 |
| `canonical_query.immutable_hits` | 4,008 |
| `semantic_db_undo_dependency_reverse_entries` | 3,584 |
| `flow_fixpoint_key_builds` | 3,158 |
| `canonical_query.ready_eligible` | 2,973 |
| `canonical_query.rejected` | 2,965 |
| `flow_join_calls` | 2,898 |
| `relation_hit_assumption_hashes` | 2,566 |
| `type_relation_assignability_checks` | 2,367 |
| `canonical_query_rejected_unsupported_query_kind` | 2,067 |
| `generic_inference_constraints_visited` | 1,837 |
| `generic_inference_solve_calls` | 1,833 |
| `generic_conformance_proof_attempts` | 1,574 |
| `generic_inference_constraints_generated` | 1,543 |
| `generic_conformance_proof_queries` | 1,453 |
| `trait_surfaces_examined` | 1,090 |
| `generic_inference_sessions` | 926 |
| `flow_loop_probes` | 794 |
| `flow_widen_calls` | 785 |
| `canonical_query_rejected_negative_local_candidate_set` | 763 |
| `flow_facts_visited` | 685 |
| `generic_inference_constraints_requeued` | 287 |
| `relation_scoped_cache_misses` | 209 |
| `semantic_reverse_closure_nodes_visited` | 176 |
| `type_substitution_summary_computations` | 166 |
| `semantic_reverse_closure_edges_considered` | 137 |
| `type_substitution_nodes_rebuilt` | 110 |
| `semantic_reverse_closure_seeds` | 87 |
| `canonical_query_rejected_final_aggregate_mismatch` | 80 |
| `relation_scoped_cache_hits` | 74 |
| `semantic_db_undo_module_key_entries` | 66 |
| `canonical_query_rejected_mutable_dependency` | 55 |
| `type_substitution_summary_hits` | 8 |
| `generic_conformance_derived_proofs` | 4 |
| `type_substitution_subtrees_skipped` | 3 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,574 | 1,601 | 1.017 | 2 |
| `generic_inference_constraints_per_solve` | 1,833 | 3,320 | 1.811 | 7 |
