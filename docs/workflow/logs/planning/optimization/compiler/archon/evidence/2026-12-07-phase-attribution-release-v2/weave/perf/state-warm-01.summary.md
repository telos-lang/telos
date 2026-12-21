# Archon performance report summary

- Run: `archon.check.weave.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **17,375.986 ms**
- Spans: **29**
- Query metric rows: **923**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 1 | 8,415.214 | 8,415.214 | 8,415.214 |
| `incremental_graph.canonicalization` | 1 | 6,526.294 | 6,526.294 | 6,526.294 |
| `universe_artifact.section_validation` | 1 | 1,206.790 | 1,206.790 | 1,206.790 |
| `archon.toolchain_load.universe` | 1 | 1,943.998 | 555.447 | 1,943.998 |
| `universe_artifact.relocation` | 1 | 125.741 | 125.741 | 125.741 |
| `archon.root_action` | 1 | 15,333.111 | 122.851 | 15,333.111 |
| `package.dependency_admission` | 1 | 83.000 | 83.000 | 83.000 |
| `package.check` | 1 | 15,210.261 | 73.827 | 15,210.261 |
| `archon.toolchain_load.universe_digest` | 1 | 53.377 | 53.377 | 53.377 |
| `universe_artifact.container_validation` | 1 | 48.952 | 48.952 | 48.952 |
| `archon.command` | 1 | 17,375.976 | 44.925 | 17,375.976 |
| `package.capture.total` | 1 | 15,048.843 | 22.993 | 15,048.843 |
| `package.executable_finalize` | 1 | 22.507 | 22.507 | 22.507 |
| `semantic.session_init` | 1 | 20.203 | 20.203 | 20.203 |
| `source_discovery` | 1 | 14.159 | 14.159 | 14.159 |
| `package.query_freeze` | 1 | 13.199 | 13.199 | 13.199 |
| `universe_artifact.file_read` | 1 | 7.067 | 7.067 | 7.067 |
| `package.dependency_fingerprints` | 1 | 5.015 | 5.015 | 5.015 |
| `package.graph_realization` | 1 | 4.591 | 4.591 | 4.591 |
| `package.documentation` | 1 | 3.764 | 3.764 | 3.764 |
| `link` | 1 | 3.156 | 3.156 | 3.156 |
| `compilation` | 1 | 8,443.216 | 2.339 | 8,443.216 |
| `archon.project_discovery` | 2 | 0.304 | 0.304 | 0.226 |
| `archon.dependency_resolution` | 1 | 0.137 | 0.137 | 0.137 |
| `archon.toolchain_load.total` | 1 | 1,997.499 | 0.095 | 1,997.499 |
| `archon.toolchain_load.definition` | 1 | 0.029 | 0.029 | 0.029 |
| `package.incremental_graph` | 1 | 6,526.295 | 0.001 | 6,526.295 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **17,375.976 ms**
- Recorder time outside root spans: **0.010 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 894 | 15 | 0 | 915 | 540 | 2,023.892 | 41.158 |
| `callable_declaration_contract` | 1554 | 973 | 0 | 531 | 0 | 695.182 | 2.622 |
| `field_signature` | 106 | 0 | 0 | 106 | 0 | 193.984 | 2.399 |
| `generic_conformance` | 56 | 0 | 0 | 107 | 0 | 32.043 | 1.588 |
| `declaration_surface` | 135 | 0 | 0 | 135 | 3 | 15.090 | 1.302 |
| `linked_name` | 586 | 0 | 0 | 586 | 0 | 7.938 | 0.068 |
| `effective_witness_route` | 96 | 48 | 0 | 48 | 0 | 5.753 | 0.186 |
| `callable_signature` | 390 | 0 | 0 | 909 | 378 | 5.133 | 0.032 |
| `source_formal_attachment` | 448 | 0 | 0 | 448 | 0 | 4.515 | 0.192 |
| `unlinked_interface` | 48 | 0 | 0 | 48 | 0 | 1.475 | 0.248 |
| `hierarchy_edge` | 120 | 0 | 0 | 120 | 0 | 1.471 | 0.056 |
| `callable_definition` | 245 | 86 | 0 | 159 | 0 | 1.115 | 0.015 |
| `module_behavior_route` | 88 | 0 | 0 | 88 | 0 | 0.841 | 0.022 |
| `associated_surface` | 120 | 0 | 0 | 120 | 0 | 0.765 | 0.062 |
| `constructor_initialization` | 124 | 0 | 0 | 124 | 0 | 0.709 | 0.018 |
| `declaration_shell` | 669 | 542 | 0 | 127 | 0 | 0.704 | 0.019 |
| `source_structure` | 48 | 0 | 0 | 48 | 0 | 0.346 | 0.016 |
| `module_static_bindings` | 192 | 144 | 0 | 48 | 0 | 0.279 | 0.017 |
| `data_declaration` | 46 | 0 | 0 | 46 | 0 | 0.277 | 0.015 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.234 | 0.097 |
| `linked_interface` | 1296 | 1248 | 0 | 48 | 0 | 0.182 | 0.009 |
| `parsed_module` | 48 | 0 | 0 | 48 | 0 | 0.173 | 0.009 |
| `module_static_binding_catalog` | 48 | 0 | 0 | 48 | 0 | 0.164 | 0.008 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.052 | 0.009 |
| `static_definition` | 7 | 0 | 0 | 7 | 0 | 0.042 | 0.014 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.041 | 0.007 |
| `trait_surface` | 221 | 6 | 0 | 2 | 0 | 0.021 | 0.013 |
| `public_export` | 2 | 0 | 0 | 2 | 0 | 0.013 | 0.009 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.006 | 0.004 |
| `conformance_dispatch` | 56 | 56 | 0 | 56 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 48 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 7 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 47 | 42 | 248.243 | 17.694 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 36 | 35 | 242.257 | 41.158 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 64 | 63 | 218.391 | 14.544 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 44 | 42 | 191.389 | 18.499 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.surface_compat }` | `` | 31 | 32 | 170.320 | 30.231 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 67 | 67 | 142.727 | 19.636 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 131 | 44 | 89.535 | 2.622 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 54 | 51 | 87.151 | 7.866 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.delegation }` | `` | 25 | 24 | 80.395 | 21.660 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 43 | 44 | 58.186 | 5.858 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.tracing }` | `` | 23 | 25 | 54.561 | 8.891 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 87 | 30 | 52.959 | 2.068 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 86 | 86 | 48.641 | 3.201 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: bench.bench }` | `` | 13 | 14 | 46.043 | 8.776 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 69 | 23 | 46.009 | 2.355 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 66 | 22 | 42.964 | 2.056 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 32 | 35 | 38.091 | 6.467 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 31 | 32 | 37.133 | 4.588 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 35 | 35 | 36.071 | 3.414 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 53 | 17 | 35.285 | 2.548 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.expect }` | `` | 12 | 11 | 32.072 | 15.831 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 45 | 15 | 30.954 | 2.117 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 26 | 26 | 30.159 | 1.588 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 66 | 26 | 29.390 | 2.430 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: support.lru }` | `` | 42 | 14 | 28.707 | 2.355 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 59 | 22 | 28.145 | 2.471 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 68 | 27 | 28.113 | 2.075 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.tape }` | `` | 15 | 16 | 27.476 | 4.823 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.contracts }` | `` | 17 | 17 | 26.910 | 7.041 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 47 | 16 | 26.721 | 2.495 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.record }` | `` | 16 | 16 | 26.031 | 5.141 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 14 | 14 | 25.263 | 1.894 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 28 | 30 | 25.131 | 1.850 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 47 | 17 | 24.783 | 1.974 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 71 | 27 | 24.330 | 2.053 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 41 | 14 | 23.931 | 2.142 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 13 | 13 | 23.386 | 1.907 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: support.lru }` | `` | 28 | 28 | 23.322 | 5.563 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.delegation }` | `` | 33 | 11 | 22.107 | 2.290 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 26 | 27 | 22.007 | 2.018 |

## Counters

| Counter | Value |
|---|---:|
| `type_normalization_calls` | 481,512 |
| `type_store_intern_requests` | 450,744 |
| `type_store_intern_hits` | 444,053 |
| `conformance_contributions_examined` | 196,756 |
| `conformance_bucket_reads` | 31,544 |
| `flow_bindings_visited` | 25,701 |
| `flow_fixpoint_entries_visited` | 20,670 |
| `type_relation_memo_misses` | 16,687 |
| `type_relation_pairs_evaluated` | 16,687 |
| `type_relation_steps` | 16,687 |
| `flow_fields_visited` | 13,591 |
| `relation_hit_assumption_hashes` | 11,239 |
| `type_relation_subtype_checks` | 10,782 |
| `type_substitution_nodes_visited` | 9,634 |
| `type_store_intern_misses` | 6,691 |
| `semantic_db_undo_dependency_entries` | 6,507 |
| `flow_states_joined` | 5,633 |
| `canonical_query.immutable_hits` | 4,343 |
| `canonical_query.total_rows_examined` | 4,108 |
| `semantic_db_undo_dependency_forward_entries` | 4,108 |
| `semantic_db_undo_product_entries` | 4,108 |
| `semantic_db_undo_query_state_entries` | 4,108 |
| `semantic_db_undo_last_known_good_entries` | 4,053 |
| `flow_fixpoint_key_builds` | 3,144 |
| `flow_widen_bindings_visited` | 3,093 |
| `generic_conformance_proof_attempts` | 2,960 |
| `flow_join_calls` | 2,756 |
| `semantic_db_undo_dependency_reverse_entries` | 2,399 |
| `canonical_query.ready_eligible` | 2,017 |
| `canonical_query.rejected` | 1,913 |
| `canonical_query_rejected_unsupported_query_kind` | 1,355 |
| `type_relation_assignability_checks` | 1,275 |
| `generic_inference_constraints_visited` | 1,203 |
| `generic_inference_solve_calls` | 1,067 |
| `trait_surfaces_examined` | 1,026 |
| `flow_facts_visited` | 1,024 |
| `generic_conformance_proof_queries` | 981 |
| `generic_inference_constraints_generated` | 941 |
| `flow_loop_probes` | 790 |
| `flow_widen_calls` | 782 |
| `generic_inference_sessions` | 560 |
| `canonical_query_rejected_negative_local_candidate_set` | 463 |
| `generic_inference_constraints_requeued` | 260 |
| `type_substitution_summary_computations` | 162 |
| `relation_scoped_cache_misses` | 127 |
| `type_substitution_nodes_rebuilt` | 122 |
| `semantic_reverse_closure_nodes_visited` | 82 |
| `relation_scoped_cache_hits` | 75 |
| `semantic_db_undo_module_key_entries` | 65 |
| `semantic_reverse_closure_seeds` | 56 |
| `canonical_query_rejected_final_aggregate_mismatch` | 55 |
| `generic_conformance_derived_proofs` | 46 |
| `semantic_reverse_closure_edges_considered` | 41 |
| `canonical_query_rejected_mutable_dependency` | 40 |
| `type_substitution_summary_hits` | 14 |
| `inference_edge_evaluations` | 12 |
| `inference_edge_queue_pushes` | 12 |
| `inference_bound_elements_copied` | 4 |
| `inference_edge_dedup_skips` | 4 |
| `type_substitution_subtrees_skipped` | 3 |
| `prior_object_read_count` | 1 |

## Distributions

| Distribution | Count | Sum | Max |
|---|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 2,960 | 3,673 | 3 |
| `generic_inference_constraints_per_solve` | 1,067 | 1,942 | 7 |
| `incremental_graph.dependencies_per_node` | 2,550 | 2,504 | 7 |
| `incremental_graph.dependency_conversion_ns` | 2,550 | 2,444,507,517 | 5,661,625 |
| `incremental_graph.node_capture_ns` | 2,550 | 6,029,221,014 | 14,460,041 |
| `incremental_graph.stable_query_key_ns` | 2,620 | 3,681,915,357 | 12,834,792 |
