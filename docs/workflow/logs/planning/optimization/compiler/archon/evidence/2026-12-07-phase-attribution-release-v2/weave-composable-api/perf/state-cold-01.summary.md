# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **28,242.173 ms**
- Spans: **29**
- Query metric rows: **1025**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 1 | 12,945.694 | 12,945.694 | 12,945.694 |
| `incremental_graph.canonicalization` | 1 | 12,888.477 | 12,888.477 | 12,888.477 |
| `universe_artifact.section_validation` | 1 | 1,250.272 | 1,250.272 | 1,250.272 |
| `archon.toolchain_load.universe` | 1 | 2,009.776 | 575.728 | 2,009.776 |
| `universe_artifact.relocation` | 1 | 126.776 | 126.776 | 126.776 |
| `archon.command` | 1 | 28,242.168 | 86.939 | 28,242.168 |
| `package.check` | 1 | 26,089.127 | 76.620 | 26,089.127 |
| `archon.toolchain_load.universe_digest` | 1 | 55.419 | 55.419 | 55.419 |
| `universe_artifact.container_validation` | 1 | 50.521 | 50.521 | 50.521 |
| `package.capture.total` | 1 | 25,997.962 | 38.532 | 25,997.962 |
| `package.executable_finalize` | 1 | 38.228 | 38.228 | 38.228 |
| `source_discovery` | 1 | 26.747 | 26.747 | 26.747 |
| `package.query_freeze` | 1 | 21.514 | 21.514 | 21.514 |
| `semantic.session_init` | 1 | 19.024 | 19.024 | 19.024 |
| `package.dependency_admission` | 1 | 14.544 | 14.544 | 14.544 |
| `universe_artifact.file_read` | 1 | 6.479 | 6.479 | 6.479 |
| `package.dependency_fingerprints` | 1 | 6.449 | 6.449 | 6.449 |
| `package.documentation` | 1 | 5.190 | 5.190 | 5.190 |
| `link` | 1 | 4.529 | 4.529 | 4.529 |
| `compilation` | 1 | 12,992.027 | 3.576 | 12,992.027 |
| `archon.project_discovery` | 2 | 0.456 | 0.456 | 0.383 |
| `archon.dependency_resolution` | 1 | 0.302 | 0.302 | 0.302 |
| `archon.toolchain_load.total` | 1 | 2,065.327 | 0.076 | 2,065.327 |
| `archon.toolchain_load.definition` | 1 | 0.056 | 0.056 | 0.056 |
| `archon.root_action` | 1 | 26,089.144 | 0.017 | 26,089.144 |
| `package.incremental_graph` | 1 | 12,888.478 | 0.001 | 12,888.478 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.000 | 0.000 | 0.000 |

## Recorder coverage

- Root-span union: **28,242.168 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1460 | 49 | 0 | 1514 | 845 | 1,787.058 | 16.804 |
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,276.920 | 13.970 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 313.641 | 3.989 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 24.212 | 2.005 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 13.428 | 0.062 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 10.114 | 0.442 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 9.951 | 0.273 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 9.903 | 0.062 |
| `source_formal_attachment` | 721 | 0 | 0 | 721 | 0 | 7.369 | 0.041 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.468 | 0.552 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 2.313 | 0.062 |
| `callable_definition` | 421 | 173 | 0 | 248 | 0 | 2.106 | 0.101 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.035 | 0.059 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.083 | 0.031 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 1.001 | 0.062 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.831 | 0.015 |
| `source_structure` | 52 | 0 | 0 | 52 | 0 | 0.446 | 0.035 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.376 | 0.138 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.352 | 0.012 |
| `module_static_bindings` | 208 | 156 | 0 | 52 | 0 | 0.289 | 0.014 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.214 | 0.011 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.196 | 0.012 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.181 | 0.009 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.069 | 0.034 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.066 | 0.019 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.052 | 0.013 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.035 | 0.010 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.016 | 0.006 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 46 | 46 | 164.917 | 16.804 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 71 | 71 | 152.817 | 14.629 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 106 | 107 | 138.835 | 11.258 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 132.035 | 2.820 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 93 | 93 | 120.590 | 7.386 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 42 | 42 | 120.005 | 6.611 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 99 | 102 | 102.186 | 7.823 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 31 | 33 | 93.175 | 14.521 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 91.093 | 2.943 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 82.311 | 2.599 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 77.073 | 13.970 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 73 | 74 | 76.660 | 4.632 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 73.206 | 2.646 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 56 | 56 | 70.120 | 7.171 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 71 | 70 | 67.408 | 4.381 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 77 | 79 | 61.970 | 1.723 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 60.146 | 2.710 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 59.528 | 2.673 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 54.915 | 2.613 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 54.151 | 2.564 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 49.803 | 2.584 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 24 | 24 | 47.555 | 7.614 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 47.290 | 2.574 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 47.031 | 2.608 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 62 | 62 | 46.821 | 3.334 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 44.715 | 2.636 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 53 | 59 | 43.130 | 2.443 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 56 | 56 | 42.333 | 2.615 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 23 | 25 | 42.060 | 6.435 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 38.115 | 2.628 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 37.700 | 2.633 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 16 | 16 | 35.865 | 5.158 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 35.499 | 2.388 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 51 | 57 | 34.922 | 5.376 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: composition }` | `` | 57 | 58 | 34.719 | 12.250 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 45 | 48 | 34.404 | 2.250 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 33.555 | 2.596 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 32.723 | 2.345 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 30.954 | 2.241 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 30.156 | 2.302 |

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
| `incremental_graph.dependency_conversion_ns` | 3,791 | 4,973,596,262 | 10,940,334 |
| `incremental_graph.node_capture_ns` | 3,791 | 11,876,762,370 | 18,435,250 |
| `incremental_graph.stable_query_key_ns` | 3,893 | 7,091,906,909 | 15,690,959 |
