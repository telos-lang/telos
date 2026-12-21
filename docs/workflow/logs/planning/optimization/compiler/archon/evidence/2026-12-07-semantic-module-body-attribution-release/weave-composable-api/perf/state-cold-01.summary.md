# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **25,234.271 ms**
- Spans: **51**
- Query metric rows: **1025**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 11,104.240 | 11,104.240 | 11,104.240 |
| `semantic.update.callable_bodies.downstream` | 1 | 5,994.947 | 5,994.947 | 5,994.947 |
| `semantic.update.callable_bodies.initial` | 1 | 3,204.829 | 3,204.829 | 3,204.829 |
| `semantic.update.callable_signatures` | 1 | 1,803.744 | 1,803.744 | 1,803.744 |
| `universe_artifact.section_validation` | 1 | 1,221.802 | 1,221.802 | 1,221.802 |
| `archon.toolchain_load.universe` | 1 | 1,989.209 | 584.232 | 1,989.209 |
| `semantic.update.source_index` | 1 | 290.018 | 290.018 | 290.018 |
| `semantic.update.conformances` | 1 | 263.903 | 263.903 | 263.903 |
| `universe_artifact.relocation` | 1 | 125.533 | 125.533 | 125.533 |
| `package.check` | 1 | 23,117.658 | 79.316 | 23,117.658 |
| `semantic.update.snapshot_publication` | 1 | 76.502 | 76.502 | 76.502 |
| `archon.command` | 1 | 25,234.263 | 72.077 | 25,234.263 |
| `archon.toolchain_load.universe_digest` | 1 | 54.706 | 54.706 | 54.706 |
| `universe_artifact.container_validation` | 1 | 50.837 | 50.837 | 50.837 |
| `semantic.update.formal_projection` | 1 | 46.384 | 46.384 | 46.384 |
| `package.capture.total` | 1 | 23,024.719 | 37.587 | 23,024.719 |
| `package.executable_finalize` | 1 | 36.205 | 36.205 | 36.205 |
| `semantic.update.declaration_surfaces` | 1 | 28.286 | 28.286 | 28.286 |
| `package.query_freeze` | 1 | 20.205 | 20.205 | 20.205 |
| `source_discovery` | 1 | 19.551 | 19.551 | 19.551 |
| `semantic.session_init` | 1 | 19.299 | 19.299 | 19.299 |
| `semantic.update.static_definitions` | 1 | 16.654 | 16.654 | 16.654 |
| `package.dependency_admission` | 1 | 13.622 | 13.622 | 13.622 |
| `semantic.update.total` | 1 | 11,768.639 | 10.482 | 11,768.639 |
| `universe_artifact.file_read` | 1 | 6.802 | 6.802 | 6.802 |
| `semantic.update.dependency_graphs` | 1 | 6.636 | 6.636 | 6.636 |
| `semantic.update.declarations` | 1 | 6.203 | 6.203 | 6.203 |
| `package.dependency_fingerprints` | 1 | 6.139 | 6.139 | 6.139 |
| `semantic.update.structural_shards` | 1 | 5.659 | 5.659 | 5.659 |
| `package.documentation` | 1 | 4.795 | 4.795 | 4.795 |
| `link` | 1 | 4.673 | 4.673 | 4.673 |
| `semantic.update.diagnostics` | 1 | 4.595 | 4.595 | 4.595 |
| `compilation` | 1 | 11,812.903 | 3.386 | 11,812.903 |
| `semantic.update.module_publication_prep` | 1 | 2.434 | 2.434 | 2.434 |
| `semantic.update.generic_headers` | 1 | 2.241 | 2.241 | 2.241 |
| `semantic.update.effects` | 1 | 1.927 | 1.927 | 1.927 |
| `semantic.update.module_initializers` | 1 | 1.602 | 1.602 | 1.602 |
| `semantic.update.inputs` | 1 | 0.788 | 0.788 | 0.788 |
| `semantic.update.module_bindings` | 1 | 0.598 | 0.598 | 0.598 |
| `archon.project_discovery` | 2 | 0.261 | 0.261 | 0.198 |
| `semantic.update.advisory` | 1 | 0.159 | 0.159 | 0.159 |
| `archon.dependency_resolution` | 1 | 0.148 | 0.148 | 0.148 |
| `archon.toolchain_load.definition` | 1 | 0.106 | 0.106 | 0.106 |
| `archon.toolchain_load.total` | 1 | 2,044.102 | 0.081 | 2,044.102 |
| `semantic.update.invalidation` | 1 | 0.049 | 0.049 | 0.049 |
| `archon.root_action` | 1 | 23,117.675 | 0.018 | 23,117.675 |
| `universe_artifact.publication` | 1 | 0.003 | 0.003 | 0.003 |
| `semantic.update.module_bodies` | 1 | 6,004.178 | 0.002 | 6,004.178 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `package.incremental_graph` | 1 | 11,104.240 | 0.001 | 11,104.240 |

## Recorder coverage

- Root-span union: **25,234.263 ms**
- Recorder time outside root spans: **0.008 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1460 | 49 | 0 | 1514 | 845 | 1,657.706 | 17.592 |
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,253.984 | 4.525 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 315.361 | 2.655 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 24.988 | 2.081 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 13.827 | 0.064 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 9.689 | 0.437 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 9.629 | 0.052 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 9.300 | 0.255 |
| `source_formal_attachment` | 721 | 0 | 0 | 721 | 0 | 6.795 | 0.053 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.317 | 0.481 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 2.160 | 0.035 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.053 | 0.062 |
| `callable_definition` | 421 | 173 | 0 | 248 | 0 | 1.931 | 0.030 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 1.075 | 0.052 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.035 | 0.021 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.832 | 0.011 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.353 | 0.012 |
| `source_structure` | 52 | 0 | 0 | 52 | 0 | 0.350 | 0.017 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.350 | 0.124 |
| `module_static_bindings` | 208 | 156 | 0 | 52 | 0 | 0.259 | 0.013 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.209 | 0.011 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.189 | 0.008 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.182 | 0.012 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.069 | 0.032 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.054 | 0.011 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.053 | 0.012 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.050 | 0.024 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.016 | 0.005 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 46 | 46 | 159.261 | 17.592 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 133.135 | 3.896 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 71 | 71 | 129.933 | 9.192 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 106 | 107 | 128.976 | 9.407 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 42 | 42 | 117.266 | 6.566 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 93 | 93 | 116.218 | 7.916 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 99 | 102 | 98.821 | 6.370 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 89.669 | 3.715 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 31 | 33 | 84.893 | 14.086 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 81.479 | 2.754 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 72.439 | 2.796 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 73 | 74 | 72.073 | 3.469 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 56 | 56 | 66.742 | 5.403 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 63.515 | 2.695 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 71 | 70 | 61.144 | 3.825 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 60.466 | 2.755 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 55.753 | 2.478 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 55.206 | 2.752 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 77 | 79 | 54.930 | 1.467 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 53.897 | 2.671 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 52.614 | 3.883 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 46.332 | 2.708 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 62 | 62 | 45.190 | 3.119 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 45.075 | 4.525 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 44.620 | 2.505 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 24 | 24 | 43.762 | 6.677 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 53 | 59 | 41.285 | 2.851 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 56 | 56 | 40.311 | 2.567 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 23 | 25 | 39.958 | 7.021 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 36.593 | 2.899 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 36.040 | 2.233 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 34.730 | 2.533 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 33.939 | 2.887 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 33.727 | 2.648 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 16 | 16 | 33.434 | 4.627 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 32.062 | 2.424 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 31.903 | 2.655 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 45 | 48 | 31.320 | 2.277 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 51 | 57 | 31.037 | 5.077 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 29.687 | 2.683 |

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
| `incremental_graph.dependency_conversion_ns` | 3,791 | 4,335.898 | 1,143.735 | 6.350 |
| `incremental_graph.node_capture_ns` | 3,791 | 10,274.413 | 2,710.212 | 7.932 |
| `incremental_graph.stable_query_key_ns` | 3,893 | 6,096.227 | 1,565.946 | 2.997 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,574 | 1,601 | 1.017 | 2 |
| `generic_inference_constraints_per_solve` | 1,833 | 3,320 | 1.811 | 7 |
| `incremental_graph.dependencies_per_node` | 3,791 | 3,892 | 1.027 | 7 |
