# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **25,961.266 ms**
- Spans: **46**
- Query metric rows: **1025**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 11,372.119 | 11,372.119 | 11,372.119 |
| `semantic.update.module_bodies` | 1 | 6,437.001 | 6,437.001 | 6,437.001 |
| `semantic.update.callable_bodies.initial` | 1 | 3,244.957 | 3,244.957 | 3,244.957 |
| `semantic.update.callable_signatures` | 1 | 1,781.724 | 1,781.724 | 1,781.724 |
| `universe_artifact.section_validation` | 1 | 1,208.987 | 1,208.987 | 1,208.987 |
| `archon.toolchain_load.universe` | 1 | 1,950.767 | 559.339 | 1,950.767 |
| `semantic.update.source_index` | 1 | 307.182 | 307.182 | 307.182 |
| `semantic.update.conformances` | 1 | 260.237 | 260.237 | 260.237 |
| `universe_artifact.relocation` | 1 | 125.828 | 125.828 | 125.828 |
| `package.check` | 1 | 23,880.978 | 83.043 | 23,880.978 |
| `semantic.update.snapshot_publication` | 1 | 82.835 | 82.835 | 82.835 |
| `archon.command` | 1 | 25,961.258 | 72.998 | 25,961.258 |
| `archon.toolchain_load.universe_digest` | 1 | 55.777 | 55.777 | 55.777 |
| `universe_artifact.container_validation` | 1 | 49.885 | 49.885 | 49.885 |
| `semantic.update.formal_projection` | 1 | 47.795 | 47.795 | 47.795 |
| `package.capture.total` | 1 | 23,783.954 | 41.237 | 23,783.954 |
| `package.executable_finalize` | 1 | 38.081 | 38.081 | 38.081 |
| `semantic.update.declaration_surfaces` | 1 | 29.002 | 29.002 | 29.002 |
| `source_discovery` | 1 | 26.142 | 26.142 | 26.142 |
| `package.query_freeze` | 1 | 22.717 | 22.717 | 22.717 |
| `semantic.session_init` | 1 | 18.602 | 18.602 | 18.602 |
| `semantic.update.static_definitions` | 1 | 17.989 | 17.989 | 17.989 |
| `package.dependency_admission` | 1 | 13.977 | 13.977 | 13.977 |
| `semantic.update.total` | 1 | 12,244.104 | 11.373 | 12,244.104 |
| `package.dependency_fingerprints` | 1 | 7.366 | 7.366 | 7.366 |
| `semantic.update.dependency_graphs` | 1 | 6.835 | 6.835 | 6.835 |
| `universe_artifact.file_read` | 1 | 6.727 | 6.727 | 6.727 |
| `semantic.update.declarations` | 1 | 6.073 | 6.073 | 6.073 |
| `semantic.update.structural_shards` | 1 | 5.564 | 5.564 | 5.564 |
| `package.documentation` | 1 | 5.264 | 5.264 | 5.264 |
| `link` | 1 | 4.814 | 4.814 | 4.814 |
| `compilation` | 1 | 12,290.506 | 3.507 | 12,290.506 |
| `semantic.update.effects` | 1 | 2.355 | 2.355 | 2.355 |
| `semantic.update.generic_headers` | 1 | 2.147 | 2.147 | 2.147 |
| `semantic.update.inputs` | 1 | 0.799 | 0.799 | 0.799 |
| `archon.project_discovery` | 2 | 0.430 | 0.430 | 0.366 |
| `semantic.update.advisory` | 1 | 0.178 | 0.178 | 0.178 |
| `archon.dependency_resolution` | 1 | 0.149 | 0.149 | 0.149 |
| `archon.toolchain_load.total` | 1 | 2,006.688 | 0.086 | 2,006.688 |
| `archon.toolchain_load.definition` | 1 | 0.059 | 0.059 | 0.059 |
| `semantic.update.invalidation` | 1 | 0.058 | 0.058 | 0.058 |
| `archon.root_action` | 1 | 23,880.993 | 0.015 | 23,880.993 |
| `package.graph_realization` | 1 | 0.004 | 0.004 | 0.004 |
| `package.incremental_graph` | 1 | 11,372.120 | 0.001 | 11,372.120 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **25,961.258 ms**
- Recorder time outside root spans: **0.008 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1460 | 49 | 0 | 1514 | 845 | 1,686.005 | 17.917 |
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,243.750 | 3.157 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 312.303 | 2.540 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 24.059 | 2.198 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 13.169 | 0.121 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 9.724 | 0.241 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 9.702 | 0.053 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 9.505 | 0.475 |
| `source_formal_attachment` | 721 | 0 | 0 | 721 | 0 | 7.603 | 0.045 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.389 | 0.566 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 2.242 | 0.073 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.181 | 0.070 |
| `callable_definition` | 421 | 173 | 0 | 248 | 0 | 1.836 | 0.027 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.120 | 0.035 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 0.984 | 0.014 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.854 | 0.012 |
| `source_structure` | 52 | 0 | 0 | 52 | 0 | 0.450 | 0.025 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.426 | 0.024 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.409 | 0.154 |
| `module_static_bindings` | 208 | 156 | 0 | 52 | 0 | 0.258 | 0.014 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.233 | 0.011 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.200 | 0.010 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.195 | 0.011 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.082 | 0.044 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.053 | 0.019 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.050 | 0.011 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.046 | 0.017 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.016 | 0.006 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 46 | 46 | 163.293 | 17.917 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 71 | 71 | 135.243 | 9.654 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 106 | 107 | 131.594 | 9.765 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 124.759 | 2.658 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 93 | 93 | 116.439 | 7.063 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 42 | 42 | 113.605 | 6.725 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 99 | 102 | 101.545 | 6.658 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 31 | 33 | 87.358 | 13.689 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 87.247 | 2.517 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 81.214 | 2.821 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 73.263 | 2.867 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 73 | 74 | 72.926 | 3.564 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 56 | 56 | 65.287 | 5.556 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 64.416 | 2.628 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 71 | 70 | 64.022 | 4.140 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 61.146 | 3.157 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 77 | 79 | 59.154 | 1.454 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 57.964 | 2.716 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 54.699 | 2.908 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 53.929 | 2.623 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 50.210 | 2.653 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 47.641 | 2.906 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 47.244 | 2.677 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 62 | 62 | 44.508 | 2.923 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 24 | 24 | 43.049 | 6.620 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 56 | 56 | 41.300 | 2.796 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 41.285 | 2.399 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 53 | 59 | 41.059 | 2.472 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 23 | 25 | 39.401 | 6.349 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 38.341 | 2.894 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 37.693 | 2.872 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 34.813 | 2.694 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 16 | 16 | 33.903 | 4.652 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 33.834 | 2.491 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 33.302 | 2.476 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 51 | 57 | 33.014 | 5.038 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 45 | 48 | 32.932 | 2.144 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 31.405 | 2.457 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 29.982 | 2.540 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 27.881 | 2.534 |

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

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 3,791 | 4,423.547 | 1,166.855 | 6.647 |
| `incremental_graph.node_capture_ns` | 3,791 | 10,510.577 | 2,772.508 | 8.246 |
| `incremental_graph.stable_query_key_ns` | 3,893 | 6,251.594 | 1,605.855 | 7.872 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,574 | 1,601 | 1.017 | 2 |
| `generic_inference_constraints_per_solve` | 1,833 | 3,320 | 1.811 | 7 |
| `incremental_graph.dependencies_per_node` | 3,791 | 3,892 | 1.027 | 7 |
