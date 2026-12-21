# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **26,819.654 ms**
- Spans: **29**
- Query metric rows: **1025**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 12,371.883 | 12,371.883 | 12,371.883 |
| `semantic.update.total` | 1 | 12,101.796 | 12,101.796 | 12,101.796 |
| `universe_artifact.section_validation` | 1 | 1,229.335 | 1,229.335 | 1,229.335 |
| `archon.toolchain_load.universe` | 1 | 1,993.080 | 581.350 | 1,993.080 |
| `universe_artifact.relocation` | 1 | 125.170 | 125.170 | 125.170 |
| `package.check` | 1 | 24,717.451 | 76.986 | 24,717.451 |
| `archon.toolchain_load.universe_digest` | 1 | 57.532 | 57.532 | 57.532 |
| `universe_artifact.container_validation` | 1 | 50.386 | 50.386 | 50.386 |
| `archon.command` | 1 | 26,819.649 | 50.322 | 26,819.649 |
| `package.executable_finalize` | 1 | 39.111 | 39.111 | 39.111 |
| `package.capture.total` | 1 | 24,626.220 | 36.042 | 24,626.220 |
| `package.query_freeze` | 1 | 21.296 | 21.296 | 21.296 |
| `source_discovery` | 1 | 18.590 | 18.590 | 18.590 |
| `semantic.session_init` | 1 | 18.131 | 18.131 | 18.131 |
| `package.dependency_admission` | 1 | 14.245 | 14.245 | 14.245 |
| `universe_artifact.file_read` | 1 | 6.839 | 6.839 | 6.839 |
| `package.dependency_fingerprints` | 1 | 6.810 | 6.810 | 6.810 |
| `package.documentation` | 1 | 4.966 | 4.966 | 4.966 |
| `link` | 1 | 4.197 | 4.197 | 4.197 |
| `compilation` | 1 | 12,148.499 | 3.396 | 12,148.499 |
| `archon.project_discovery` | 2 | 0.624 | 0.624 | 0.512 |
| `archon.dependency_resolution` | 1 | 0.360 | 0.360 | 0.360 |
| `archon.toolchain_load.definition` | 1 | 0.185 | 0.185 | 0.185 |
| `archon.toolchain_load.total` | 1 | 2,050.876 | 0.079 | 2,050.876 |
| `archon.root_action` | 1 | 24,717.467 | 0.016 | 24,717.467 |
| `package.incremental_graph` | 1 | 12,371.885 | 0.001 | 12,371.885 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.000 | 0.000 | 0.000 |

## Recorder coverage

- Root-span union: **26,819.649 ms**
- Recorder time outside root spans: **0.005 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1460 | 49 | 0 | 1514 | 845 | 1,724.601 | 17.456 |
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,259.983 | 3.127 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 312.727 | 2.520 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 24.808 | 2.068 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 14.401 | 0.058 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 10.075 | 0.039 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 9.880 | 0.435 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 9.467 | 0.223 |
| `source_formal_attachment` | 721 | 0 | 0 | 721 | 0 | 7.671 | 0.064 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 2.276 | 0.026 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.260 | 0.470 |
| `callable_definition` | 421 | 173 | 0 | 248 | 0 | 1.964 | 0.029 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 1.953 | 0.058 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.013 | 0.021 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 0.949 | 0.018 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.814 | 0.011 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.379 | 0.015 |
| `source_structure` | 52 | 0 | 0 | 52 | 0 | 0.379 | 0.020 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.353 | 0.129 |
| `module_static_bindings` | 208 | 156 | 0 | 52 | 0 | 0.291 | 0.014 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.195 | 0.011 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.183 | 0.008 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.176 | 0.008 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.070 | 0.033 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.057 | 0.014 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.053 | 0.012 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.047 | 0.017 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.017 | 0.006 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 46 | 46 | 167.591 | 17.456 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 71 | 71 | 137.276 | 9.668 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 106 | 107 | 132.882 | 9.640 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 125.327 | 2.437 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 93 | 93 | 118.045 | 7.650 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 42 | 42 | 117.067 | 6.414 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 99 | 102 | 100.732 | 6.388 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 31 | 33 | 93.699 | 14.455 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 85.960 | 2.360 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 81.837 | 2.798 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 73 | 74 | 76.541 | 4.698 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 74.343 | 3.127 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 71 | 70 | 65.839 | 4.255 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 65.382 | 2.877 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 56 | 56 | 65.048 | 5.207 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 62.111 | 2.651 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 77 | 79 | 57.805 | 1.418 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 56.523 | 2.351 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 56.294 | 2.730 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 52.654 | 2.382 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 51.032 | 2.502 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 47.948 | 2.634 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 62 | 62 | 47.238 | 3.108 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 46.826 | 2.504 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 24 | 24 | 45.086 | 6.632 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 42.692 | 2.287 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 53 | 59 | 41.522 | 2.422 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 56 | 56 | 40.506 | 2.491 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 23 | 25 | 40.168 | 6.228 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 38.249 | 2.658 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 38.063 | 2.885 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 36.892 | 2.442 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 16 | 16 | 36.113 | 5.414 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 34.545 | 2.793 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 33.400 | 2.265 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 45 | 48 | 33.395 | 2.045 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 51 | 57 | 31.840 | 4.989 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 31.142 | 2.685 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 30.726 | 2.241 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 29.578 | 2.109 |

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

## Distributions

| Distribution | Count | Sum | Max |
|---|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,574 | 1,601 | 2 |
| `generic_inference_constraints_per_solve` | 1,833 | 3,320 | 7 |
| `incremental_graph.dependencies_per_node` | 3,791 | 3,892 | 7 |
| `incremental_graph.dependency_conversion_ns` | 3,791 | 4,854,646,783 | 11,620,500 |
| `incremental_graph.node_capture_ns` | 3,791 | 11,512,613,158 | 13,981,375 |
| `incremental_graph.stable_query_key_ns` | 3,893 | 6,818,239,073 | 11,908,333 |
