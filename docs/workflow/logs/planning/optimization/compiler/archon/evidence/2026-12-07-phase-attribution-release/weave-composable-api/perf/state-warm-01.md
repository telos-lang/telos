# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **25,202.027 ms**
- Spans: **24**
- Query metric rows: **1025**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `compilation` | 1 | 11,613.522 | 11,613.522 | 11,613.522 |
| `package.incremental_graph` | 1 | 11,289.945 | 11,289.945 | 11,289.945 |
| `universe_artifact.section_validation` | 1 | 1,201.286 | 1,201.286 | 1,201.286 |
| `archon.toolchain_load.universe` | 1 | 1,992.498 | 606.427 | 1,992.498 |
| `universe_artifact.relocation` | 1 | 127.297 | 127.297 | 127.297 |
| `package.check` | 1 | 23,107.989 | 81.647 | 23,107.989 |
| `archon.toolchain_load.universe_digest` | 1 | 57.500 | 57.500 | 57.500 |
| `package.capture.total` | 1 | 23,011.896 | 56.897 | 23,011.896 |
| `universe_artifact.container_validation` | 1 | 50.503 | 50.503 | 50.503 |
| `archon.command` | 1 | 25,202.011 | 42.960 | 25,202.011 |
| `package.query_freeze` | 1 | 20.499 | 20.499 | 20.499 |
| `source_discovery` | 1 | 20.114 | 20.114 | 20.114 |
| `package.dependency_admission` | 1 | 14.444 | 14.444 | 14.444 |
| `universe_artifact.file_read` | 1 | 6.984 | 6.984 | 6.984 |
| `package.dependency_fingerprints` | 1 | 6.106 | 6.106 | 6.106 |
| `package.documentation` | 1 | 4.813 | 4.813 | 4.813 |
| `archon.project_discovery` | 2 | 0.553 | 0.553 | 0.437 |
| `archon.dependency_resolution` | 1 | 0.264 | 0.264 | 0.264 |
| `archon.toolchain_load.definition` | 1 | 0.170 | 0.170 | 0.170 |
| `archon.toolchain_load.total` | 1 | 2,050.227 | 0.059 | 2,050.227 |
| `archon.root_action` | 1 | 23,108.006 | 0.017 | 23,108.006 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **25,202.011 ms**
- Recorder time outside root spans: **0.016 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1460 | 49 | 0 | 1514 | 845 | 1,610.955 | 15.833 |
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,169.247 | 3.309 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 287.980 | 2.344 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 22.333 | 2.037 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 11.313 | 0.115 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 9.051 | 0.420 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 8.943 | 0.180 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 8.817 | 0.069 |
| `source_formal_attachment` | 721 | 0 | 0 | 721 | 0 | 7.137 | 0.073 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.469 | 0.452 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.078 | 0.052 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 1.954 | 0.032 |
| `callable_definition` | 421 | 173 | 0 | 248 | 0 | 1.637 | 0.045 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.050 | 0.015 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 0.927 | 0.013 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.845 | 0.011 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.375 | 0.135 |
| `source_structure` | 52 | 0 | 0 | 52 | 0 | 0.367 | 0.023 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.355 | 0.013 |
| `module_static_bindings` | 208 | 156 | 0 | 52 | 0 | 0.272 | 0.015 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.206 | 0.009 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.186 | 0.007 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.184 | 0.010 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.074 | 0.035 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.060 | 0.012 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.058 | 0.020 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.051 | 0.015 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.018 | 0.005 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 46 | 46 | 154.121 | 15.833 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 134.620 | 3.309 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 71 | 71 | 124.936 | 8.514 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 106 | 107 | 124.378 | 9.294 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 42 | 42 | 112.644 | 6.659 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 93 | 93 | 111.656 | 7.010 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 31 | 33 | 95.318 | 13.038 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 99 | 102 | 91.972 | 6.436 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 82.561 | 2.261 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 74.645 | 2.355 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 73 | 74 | 69.096 | 2.854 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 66.502 | 2.543 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 56 | 56 | 62.357 | 5.047 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 71 | 70 | 59.455 | 3.895 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 57.183 | 2.304 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 77 | 79 | 55.355 | 1.350 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 54.200 | 2.064 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 52.645 | 2.429 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 51.689 | 2.694 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 51.573 | 2.466 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 45.449 | 2.343 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 42.925 | 2.489 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 62 | 62 | 42.033 | 2.770 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 42.008 | 2.038 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 24 | 24 | 41.198 | 6.383 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 40.469 | 2.447 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 56 | 56 | 40.278 | 2.932 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 53 | 59 | 38.979 | 2.346 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 38.072 | 2.812 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 23 | 25 | 37.516 | 5.771 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 34.712 | 2.006 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 33.002 | 2.034 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 16 | 16 | 32.783 | 4.499 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 45 | 48 | 30.997 | 1.941 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 30.576 | 2.322 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 30.189 | 2.052 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 51 | 57 | 29.700 | 4.660 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 28.778 | 1.913 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 27.526 | 2.241 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 26.689 | 2.109 |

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
