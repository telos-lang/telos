# Archon performance report summary

- Run: `archon.check.weave.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **19,008.767 ms**
- Spans: **29**
- Query metric rows: **923**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 1 | 8,931.641 | 8,931.641 | 8,931.641 |
| `incremental_graph.canonicalization` | 1 | 7,567.197 | 7,567.197 | 7,567.197 |
| `universe_artifact.section_validation` | 1 | 1,200.117 | 1,200.117 | 1,200.117 |
| `archon.toolchain_load.universe` | 1 | 1,977.708 | 595.788 | 1,977.708 |
| `archon.root_action` | 1 | 16,922.221 | 135.522 | 16,922.221 |
| `universe_artifact.relocation` | 1 | 124.996 | 124.996 | 124.996 |
| `package.dependency_admission` | 1 | 85.798 | 85.798 | 85.798 |
| `package.check` | 1 | 16,786.699 | 84.403 | 16,786.699 |
| `archon.command` | 1 | 19,008.761 | 54.107 | 19,008.761 |
| `archon.toolchain_load.universe_digest` | 1 | 53.917 | 53.917 | 53.917 |
| `universe_artifact.container_validation` | 1 | 50.186 | 50.186 | 50.186 |
| `package.capture.total` | 1 | 16,611.601 | 26.085 | 16,611.601 |
| `package.executable_finalize` | 1 | 22.844 | 22.844 | 22.844 |
| `semantic.session_init` | 1 | 20.703 | 20.703 | 20.703 |
| `source_discovery` | 1 | 16.056 | 16.056 | 16.056 |
| `package.query_freeze` | 1 | 12.841 | 12.841 | 12.841 |
| `universe_artifact.file_read` | 1 | 6.620 | 6.620 | 6.620 |
| `package.dependency_fingerprints` | 1 | 5.280 | 5.280 | 5.280 |
| `package.graph_realization` | 1 | 4.895 | 4.895 | 4.895 |
| `package.documentation` | 1 | 3.851 | 3.851 | 3.851 |
| `link` | 1 | 2.826 | 2.826 | 2.826 |
| `compilation` | 1 | 8,959.586 | 2.275 | 8,959.586 |
| `archon.project_discovery` | 2 | 0.476 | 0.476 | 0.394 |
| `archon.dependency_resolution` | 1 | 0.248 | 0.248 | 0.248 |
| `archon.toolchain_load.total` | 1 | 2,031.710 | 0.060 | 2,031.710 |
| `archon.toolchain_load.definition` | 1 | 0.026 | 0.026 | 0.026 |
| `package.incremental_graph` | 1 | 7,567.198 | 0.001 | 7,567.198 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **19,008.761 ms**
- Recorder time outside root spans: **0.005 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 894 | 15 | 0 | 915 | 540 | 2,140.822 | 48.644 |
| `callable_declaration_contract` | 1554 | 973 | 0 | 531 | 0 | 789.440 | 30.892 |
| `field_signature` | 106 | 0 | 0 | 106 | 0 | 221.155 | 13.171 |
| `generic_conformance` | 56 | 0 | 0 | 107 | 0 | 31.779 | 1.373 |
| `declaration_surface` | 135 | 0 | 0 | 135 | 3 | 15.956 | 1.230 |
| `linked_name` | 586 | 0 | 0 | 586 | 0 | 8.624 | 0.071 |
| `effective_witness_route` | 96 | 48 | 0 | 48 | 0 | 6.074 | 0.257 |
| `callable_signature` | 390 | 0 | 0 | 909 | 378 | 5.631 | 0.077 |
| `source_formal_attachment` | 448 | 0 | 0 | 448 | 0 | 4.838 | 0.159 |
| `hierarchy_edge` | 120 | 0 | 0 | 120 | 0 | 1.833 | 0.067 |
| `unlinked_interface` | 48 | 0 | 0 | 48 | 0 | 1.507 | 0.266 |
| `callable_definition` | 245 | 86 | 0 | 159 | 0 | 1.081 | 0.028 |
| `declaration_shell` | 669 | 542 | 0 | 127 | 0 | 1.016 | 0.129 |
| `module_behavior_route` | 88 | 0 | 0 | 88 | 0 | 0.856 | 0.020 |
| `constructor_initialization` | 124 | 0 | 0 | 124 | 0 | 0.694 | 0.020 |
| `associated_surface` | 120 | 0 | 0 | 120 | 0 | 0.606 | 0.012 |
| `source_structure` | 48 | 0 | 0 | 48 | 0 | 0.369 | 0.026 |
| `module_static_bindings` | 192 | 144 | 0 | 48 | 0 | 0.359 | 0.050 |
| `linked_interface` | 1296 | 1248 | 0 | 48 | 0 | 0.315 | 0.028 |
| `data_declaration` | 46 | 0 | 0 | 46 | 0 | 0.263 | 0.011 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.246 | 0.102 |
| `parsed_module` | 48 | 0 | 0 | 48 | 0 | 0.179 | 0.008 |
| `module_static_binding_catalog` | 48 | 0 | 0 | 48 | 0 | 0.166 | 0.011 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.053 | 0.011 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.042 | 0.006 |
| `static_definition` | 7 | 0 | 0 | 7 | 0 | 0.037 | 0.009 |
| `trait_surface` | 221 | 6 | 0 | 2 | 0 | 0.023 | 0.014 |
| `public_export` | 2 | 0 | 0 | 2 | 0 | 0.014 | 0.010 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.006 | 0.003 |
| `conformance_dispatch` | 56 | 56 | 0 | 56 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 48 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 7 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 47 | 42 | 289.418 | 25.054 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 36 | 35 | 255.264 | 48.644 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 44 | 42 | 252.866 | 39.389 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 64 | 63 | 237.571 | 16.455 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.surface_compat }` | `` | 31 | 32 | 159.164 | 30.331 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 67 | 67 | 131.225 | 16.990 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 131 | 44 | 105.616 | 14.821 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 54 | 51 | 103.176 | 15.479 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.delegation }` | `` | 25 | 24 | 64.013 | 8.932 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 87 | 30 | 59.115 | 2.590 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 43 | 44 | 58.765 | 6.296 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.tracing }` | `` | 23 | 25 | 54.716 | 9.402 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.record }` | `` | 51 | 19 | 50.126 | 30.892 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 86 | 86 | 49.894 | 3.792 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 69 | 23 | 49.149 | 2.817 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: bench.bench }` | `` | 13 | 14 | 48.619 | 8.302 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 66 | 22 | 46.213 | 2.635 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 31 | 32 | 46.181 | 9.122 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 32 | 35 | 38.530 | 6.719 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 35 | 35 | 37.446 | 3.477 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 53 | 17 | 35.357 | 2.370 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 11 | 11 | 33.989 | 13.171 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 45 | 15 | 32.834 | 2.663 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 66 | 26 | 32.449 | 3.487 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 68 | 27 | 30.818 | 2.455 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 71 | 27 | 30.570 | 3.205 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 26 | 26 | 30.034 | 1.373 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: support.lru }` | `` | 42 | 14 | 29.716 | 2.493 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 47 | 16 | 29.034 | 2.423 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.contracts }` | `` | 17 | 17 | 28.567 | 7.572 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 14 | 14 | 27.117 | 2.267 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 47 | 17 | 27.077 | 2.477 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.tape }` | `` | 15 | 16 | 27.044 | 4.771 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 59 | 22 | 26.512 | 2.105 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 28 | 30 | 26.281 | 2.244 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.record }` | `` | 16 | 16 | 26.062 | 5.348 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 41 | 14 | 25.389 | 2.497 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 13 | 13 | 25.069 | 2.323 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: support.lru }` | `` | 28 | 28 | 23.208 | 5.329 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.surface_compat }` | `` | 46 | 18 | 22.722 | 2.871 |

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

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 2,550 | 2,757.554 | 1,081.394 | 12.592 |
| `incremental_graph.node_capture_ns` | 2,550 | 6,901.966 | 2,706.653 | 14.894 |
| `incremental_graph.stable_query_key_ns` | 2,620 | 4,273.575 | 1,631.135 | 13.454 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 2,960 | 3,673 | 1.241 | 3 |
| `generic_inference_constraints_per_solve` | 1,067 | 1,942 | 1.820 | 7 |
| `incremental_graph.dependencies_per_node` | 2,550 | 2,504 | 0.982 | 7 |
