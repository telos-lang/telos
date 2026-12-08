# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **25,744.869 ms**
- Spans: **46**
- Query metric rows: **1025**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 11,342.465 | 11,342.465 | 11,342.465 |
| `semantic.update.module_bodies` | 1 | 6,358.173 | 6,358.173 | 6,358.173 |
| `semantic.update.callable_bodies.initial` | 1 | 3,188.463 | 3,188.463 | 3,188.463 |
| `semantic.update.callable_signatures` | 1 | 1,764.836 | 1,764.836 | 1,764.836 |
| `universe_artifact.section_validation` | 1 | 1,202.401 | 1,202.401 | 1,202.401 |
| `archon.toolchain_load.universe` | 1 | 1,957.452 | 570.278 | 1,957.452 |
| `semantic.update.source_index` | 1 | 309.340 | 309.340 | 309.340 |
| `semantic.update.conformances` | 1 | 253.424 | 253.424 | 253.424 |
| `universe_artifact.relocation` | 1 | 128.442 | 128.442 | 128.442 |
| `semantic.update.snapshot_publication` | 1 | 87.632 | 87.632 | 87.632 |
| `package.check` | 1 | 23,693.956 | 79.848 | 23,693.956 |
| `archon.toolchain_load.universe_digest` | 1 | 54.556 | 54.556 | 54.556 |
| `semantic.update.formal_projection` | 1 | 52.242 | 52.242 | 52.242 |
| `universe_artifact.container_validation` | 1 | 49.669 | 49.669 | 49.669 |
| `package.executable_finalize` | 1 | 40.002 | 40.002 | 40.002 |
| `archon.command` | 1 | 25,744.861 | 38.372 | 25,744.861 |
| `package.capture.total` | 1 | 23,599.171 | 38.045 | 23,599.171 |
| `semantic.update.declaration_surfaces` | 1 | 28.458 | 28.458 | 28.458 |
| `package.query_freeze` | 1 | 22.119 | 22.119 | 22.119 |
| `source_discovery` | 1 | 19.859 | 19.859 | 19.859 |
| `semantic.update.static_definitions` | 1 | 19.501 | 19.501 | 19.501 |
| `semantic.session_init` | 1 | 18.644 | 18.644 | 18.644 |
| `package.dependency_admission` | 1 | 14.936 | 14.936 | 14.936 |
| `semantic.update.total` | 1 | 12,097.931 | 12.135 | 12,097.931 |
| `package.dependency_fingerprints` | 1 | 7.138 | 7.138 | 7.138 |
| `semantic.update.dependency_graphs` | 1 | 6.961 | 6.961 | 6.961 |
| `universe_artifact.file_read` | 1 | 6.661 | 6.661 | 6.661 |
| `semantic.update.declarations` | 1 | 6.127 | 6.127 | 6.127 |
| `semantic.update.structural_shards` | 1 | 5.294 | 5.294 | 5.294 |
| `package.documentation` | 1 | 5.110 | 5.110 | 5.110 |
| `link` | 1 | 4.071 | 4.071 | 4.071 |
| `compilation` | 1 | 12,145.790 | 3.786 | 12,145.790 |
| `semantic.update.effects` | 1 | 2.177 | 2.177 | 2.177 |
| `semantic.update.generic_headers` | 1 | 2.140 | 2.140 | 2.140 |
| `semantic.update.inputs` | 1 | 0.828 | 0.828 | 0.828 |
| `archon.project_discovery` | 2 | 0.246 | 0.246 | 0.186 |
| `semantic.update.advisory` | 1 | 0.159 | 0.159 | 0.159 |
| `archon.dependency_resolution` | 1 | 0.149 | 0.149 | 0.149 |
| `archon.toolchain_load.total` | 1 | 2,012.120 | 0.081 | 2,012.120 |
| `semantic.update.invalidation` | 1 | 0.042 | 0.042 | 0.042 |
| `archon.toolchain_load.definition` | 1 | 0.031 | 0.031 | 0.031 |
| `archon.root_action` | 1 | 23,693.973 | 0.017 | 23,693.973 |
| `package.incremental_graph` | 1 | 11,342.466 | 0.001 | 11,342.466 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **25,744.861 ms**
- Recorder time outside root spans: **0.008 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1460 | 49 | 0 | 1514 | 845 | 1,674.374 | 17.493 |
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,227.798 | 3.211 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 309.446 | 2.844 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 23.856 | 2.256 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 12.663 | 0.060 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 9.672 | 0.109 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 9.467 | 0.431 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 9.054 | 0.256 |
| `source_formal_attachment` | 721 | 0 | 0 | 721 | 0 | 8.002 | 0.098 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.520 | 0.508 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.108 | 0.080 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 2.086 | 0.033 |
| `callable_definition` | 421 | 173 | 0 | 248 | 0 | 1.719 | 0.022 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.129 | 0.024 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 1.002 | 0.018 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.867 | 0.011 |
| `source_structure` | 52 | 0 | 0 | 52 | 0 | 0.547 | 0.068 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.489 | 0.186 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.449 | 0.035 |
| `module_static_bindings` | 208 | 156 | 0 | 52 | 0 | 0.318 | 0.028 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.239 | 0.011 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.193 | 0.009 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.182 | 0.012 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.087 | 0.028 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.076 | 0.037 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.061 | 0.015 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.037 | 0.013 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.015 | 0.005 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 46 | 46 | 159.138 | 17.493 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 71 | 71 | 131.729 | 9.050 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 130.546 | 2.817 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 106 | 107 | 130.156 | 9.597 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 93 | 93 | 115.665 | 7.481 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 42 | 42 | 111.067 | 6.132 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 99 | 102 | 98.102 | 6.402 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 31 | 33 | 88.836 | 14.440 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 85.093 | 2.694 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 80.752 | 2.594 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 73 | 74 | 70.847 | 2.924 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 67.537 | 2.689 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 56 | 56 | 65.976 | 5.881 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 71 | 70 | 62.434 | 4.752 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 60.097 | 2.609 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 77 | 79 | 59.269 | 1.421 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 56.314 | 2.497 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 55.771 | 2.466 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 55.140 | 2.931 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 53.291 | 2.461 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 49.927 | 2.671 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 45.408 | 2.601 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 62 | 62 | 45.158 | 3.229 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 45.125 | 2.515 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 43.749 | 2.579 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 24 | 24 | 42.143 | 6.454 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 56 | 56 | 41.304 | 2.780 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 53 | 59 | 41.072 | 2.603 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 23 | 25 | 40.006 | 6.276 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 38.049 | 2.631 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 37.133 | 2.689 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 36.731 | 2.463 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 16 | 16 | 34.840 | 5.090 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 34.084 | 2.661 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 51 | 57 | 32.397 | 5.211 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 45 | 48 | 31.998 | 1.973 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 31.870 | 2.259 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 31.758 | 2.702 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 30.536 | 3.211 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 29.494 | 2.464 |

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
| `incremental_graph.dependency_conversion_ns` | 3,791 | 4,412.128 | 1,163.843 | 6.192 |
| `incremental_graph.node_capture_ns` | 3,791 | 10,484.505 | 2,765.630 | 7.714 |
| `incremental_graph.stable_query_key_ns` | 3,893 | 6,233.720 | 1,601.264 | 2.587 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,574 | 1,601 | 1.017 | 2 |
| `generic_inference_constraints_per_solve` | 1,833 | 3,320 | 1.811 | 7 |
| `incremental_graph.dependencies_per_node` | 3,791 | 3,892 | 1.027 | 7 |
