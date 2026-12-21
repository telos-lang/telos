# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **27,092.108 ms**
- Spans: **29**
- Query metric rows: **1025**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 1 | 12,976.688 | 12,976.688 | 12,976.688 |
| `incremental_graph.canonicalization` | 1 | 11,750.747 | 11,750.747 | 11,750.747 |
| `universe_artifact.section_validation` | 1 | 1,201.726 | 1,201.726 | 1,201.726 |
| `archon.toolchain_load.universe` | 1 | 1,987.317 | 599.468 | 1,987.317 |
| `universe_artifact.relocation` | 1 | 129.479 | 129.479 | 129.479 |
| `package.check` | 1 | 24,990.576 | 86.546 | 24,990.576 |
| `archon.toolchain_load.universe_digest` | 1 | 59.844 | 59.844 | 59.844 |
| `archon.command` | 1 | 27,092.102 | 53.166 | 27,092.102 |
| `universe_artifact.container_validation` | 1 | 49.811 | 49.811 | 49.811 |
| `package.capture.total` | 1 | 24,889.622 | 40.665 | 24,889.622 |
| `package.executable_finalize` | 1 | 38.072 | 38.072 | 38.072 |
| `package.query_freeze` | 1 | 21.984 | 21.984 | 21.984 |
| `source_discovery` | 1 | 21.547 | 21.547 | 21.547 |
| `semantic.session_init` | 1 | 19.675 | 19.675 | 19.675 |
| `package.dependency_admission` | 1 | 14.407 | 14.407 | 14.407 |
| `package.dependency_fingerprints` | 1 | 7.303 | 7.303 | 7.303 |
| `universe_artifact.file_read` | 1 | 6.833 | 6.833 | 6.833 |
| `package.documentation` | 1 | 5.336 | 5.336 | 5.336 |
| `link` | 1 | 4.184 | 4.184 | 4.184 |
| `compilation` | 1 | 13,022.363 | 3.420 | 13,022.363 |
| `archon.project_discovery` | 2 | 0.590 | 0.590 | 0.480 |
| `archon.dependency_resolution` | 1 | 0.328 | 0.328 | 0.328 |
| `archon.toolchain_load.definition` | 1 | 0.189 | 0.189 | 0.189 |
| `archon.toolchain_load.total` | 1 | 2,047.426 | 0.076 | 2,047.426 |
| `archon.root_action` | 1 | 24,990.592 | 0.017 | 24,990.592 |
| `package.incremental_graph` | 1 | 11,750.748 | 0.001 | 11,750.748 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.000 | 0.000 | 0.000 |

## Recorder coverage

- Root-span union: **27,092.102 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1460 | 49 | 0 | 1514 | 845 | 1,776.139 | 17.289 |
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,306.875 | 12.915 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 313.867 | 2.681 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 26.146 | 2.006 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 13.822 | 0.098 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 10.027 | 0.443 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 9.682 | 0.053 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 9.454 | 0.226 |
| `source_formal_attachment` | 721 | 0 | 0 | 721 | 0 | 7.351 | 0.073 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 2.249 | 0.034 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 2.236 | 0.455 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.063 | 0.065 |
| `callable_definition` | 421 | 173 | 0 | 248 | 0 | 1.916 | 0.027 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.250 | 0.020 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 1.099 | 0.018 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.942 | 0.042 |
| `source_structure` | 52 | 0 | 0 | 52 | 0 | 0.424 | 0.020 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.397 | 0.020 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.369 | 0.141 |
| `module_static_bindings` | 208 | 156 | 0 | 52 | 0 | 0.307 | 0.020 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.204 | 0.009 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.204 | 0.013 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.186 | 0.011 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.072 | 0.034 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.062 | 0.018 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.049 | 0.010 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.037 | 0.013 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.018 | 0.006 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 46 | 46 | 166.188 | 17.289 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 106 | 107 | 161.254 | 15.335 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 145.361 | 12.915 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 71 | 71 | 138.147 | 9.428 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 93 | 93 | 120.421 | 7.372 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 42 | 42 | 119.419 | 6.938 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 99 | 102 | 111.739 | 6.320 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 93.916 | 2.759 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 31 | 33 | 88.175 | 14.244 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 81.735 | 2.830 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 73 | 74 | 77.138 | 3.424 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 73.233 | 2.767 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 56 | 56 | 68.829 | 5.727 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 67.819 | 8.588 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 66.156 | 7.865 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 71 | 70 | 65.143 | 3.971 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 63.191 | 2.709 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 59.925 | 2.604 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 77 | 79 | 59.675 | 1.447 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 56.891 | 2.528 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 49.055 | 2.566 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 47.924 | 2.640 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 47.388 | 2.522 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 62 | 62 | 47.125 | 3.272 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 44.532 | 2.736 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 24 | 24 | 43.520 | 6.879 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 56 | 56 | 43.220 | 2.597 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.tracing }` | `` | 23 | 25 | 41.869 | 7.134 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 53 | 59 | 41.578 | 2.689 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 38.272 | 2.852 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 37.164 | 2.526 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 37.061 | 2.855 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.exact_route }` | `` | 16 | 16 | 36.353 | 5.272 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 45 | 48 | 35.456 | 2.319 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 35.059 | 2.712 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 51 | 57 | 33.353 | 5.080 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 32.824 | 2.432 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 31.474 | 2.249 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 29.662 | 2.468 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 28.275 | 2.559 |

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
| `incremental_graph.dependency_conversion_ns` | 3,791 | 4,535.233 | 1,196.316 | 6.511 |
| `incremental_graph.node_capture_ns` | 3,791 | 10,852.026 | 2,862.576 | 20.112 |
| `incremental_graph.stable_query_key_ns` | 3,893 | 6,483.635 | 1,665.460 | 14.896 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,574 | 1,601 | 1.017 | 2 |
| `generic_inference_constraints_per_solve` | 1,833 | 3,320 | 1.811 | 7 |
| `incremental_graph.dependencies_per_node` | 3,791 | 3,892 | 1.027 | 7 |
