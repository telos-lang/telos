# Archon performance report summary

- Run: `archon.check.weave.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **19,921.168 ms**
- Spans: **43**
- Query metric rows: **1250**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 2 | 9,409.705 | 9,409.705 | 7,742.705 |
| `incremental_graph.canonicalization` | 2 | 7,302.055 | 7,302.055 | 6,387.713 |
| `universe_artifact.section_validation` | 1 | 1,216.716 | 1,216.716 | 1,216.716 |
| `archon.root_action` | 1 | 17,795.918 | 762.000 | 17,795.918 |
| `archon.toolchain_load.universe` | 1 | 1,998.541 | 599.786 | 1,998.541 |
| `universe_artifact.relocation` | 1 | 122.843 | 122.843 | 122.843 |
| `package.dependency_admission` | 2 | 98.775 | 98.775 | 85.153 |
| `archon.command` | 1 | 19,921.162 | 69.080 | 19,921.162 |
| `package.check` | 1 | 14,391.687 | 65.110 | 14,391.687 |
| `archon.toolchain_load.universe_digest` | 1 | 56.471 | 56.471 | 56.471 |
| `universe_artifact.container_validation` | 1 | 51.993 | 51.993 | 51.993 |
| `semantic.session_init` | 2 | 36.781 | 36.781 | 18.562 |
| `package.capture.total` | 2 | 16,864.551 | 31.967 | 14,236.339 |
| `package.executable_finalize` | 2 | 27.325 | 27.325 | 21.689 |
| `source_discovery` | 2 | 22.197 | 22.197 | 18.870 |
| `package.query_freeze` | 2 | 17.440 | 17.440 | 12.897 |
| `universe_artifact.file_read` | 1 | 7.203 | 7.203 | 7.203 |
| `package.dependency_fingerprints` | 2 | 6.163 | 6.163 | 4.340 |
| `package.graph_realization` | 1 | 5.085 | 5.085 | 5.085 |
| `package.documentation` | 2 | 4.634 | 4.634 | 3.626 |
| `link` | 2 | 3.353 | 3.353 | 2.690 |
| `compilation` | 2 | 9,443.312 | 2.929 | 7,769.281 |
| `archon.project_discovery` | 2 | 0.530 | 0.530 | 0.414 |
| `vm.kernel` | 1 | 0.398 | 0.398 | 0.398 |
| `archon.dependency_resolution` | 1 | 0.330 | 0.330 | 0.330 |
| `archon.toolchain_load.definition` | 1 | 0.215 | 0.215 | 0.215 |
| `archon.toolchain_load.total` | 1 | 2,055.304 | 0.076 | 2,055.304 |
| `package.incremental_graph` | 2 | 7,302.056 | 0.001 | 6,387.714 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **19,921.162 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1144 | 15 | 0 | 1191 | 684 | 2,187.299 | 43.256 |
| `callable_declaration_contract` | 2210 | 1344 | 0 | 806 | 0 | 891.948 | 2.628 |
| `field_signature` | 132 | 0 | 0 | 132 | 0 | 240.829 | 2.772 |
| `generic_conformance` | 63 | 0 | 0 | 118 | 0 | 33.805 | 1.434 |
| `declaration_surface` | 222 | 0 | 0 | 222 | 10 | 17.361 | 1.187 |
| `linked_name` | 788 | 0 | 0 | 788 | 0 | 9.580 | 0.042 |
| `callable_signature` | 584 | 0 | 0 | 1317 | 511 | 7.280 | 0.030 |
| `effective_witness_route` | 116 | 58 | 0 | 58 | 0 | 7.120 | 0.320 |
| `source_formal_attachment` | 599 | 0 | 0 | 599 | 0 | 5.801 | 0.159 |
| `hierarchy_edge` | 188 | 0 | 0 | 188 | 0 | 1.991 | 0.072 |
| `unlinked_interface` | 65 | 0 | 0 | 65 | 0 | 1.973 | 0.251 |
| `callable_definition` | 374 | 116 | 0 | 258 | 0 | 1.580 | 0.025 |
| `module_behavior_route` | 169 | 0 | 0 | 169 | 0 | 1.471 | 0.030 |
| `constructor_initialization` | 194 | 0 | 0 | 194 | 0 | 0.957 | 0.013 |
| `declaration_shell` | 878 | 683 | 0 | 195 | 0 | 0.951 | 0.016 |
| `associated_surface` | 188 | 0 | 0 | 188 | 0 | 0.863 | 0.011 |
| `data_declaration` | 93 | 0 | 0 | 93 | 0 | 0.461 | 0.013 |
| `source_structure` | 65 | 0 | 0 | 65 | 0 | 0.443 | 0.027 |
| `module_static_bindings` | 260 | 195 | 0 | 65 | 0 | 0.328 | 0.012 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.263 | 0.117 |
| `linked_interface` | 1754 | 1689 | 0 | 65 | 0 | 0.234 | 0.009 |
| `module_static_binding_catalog` | 65 | 0 | 0 | 65 | 0 | 0.218 | 0.016 |
| `parsed_module` | 65 | 0 | 0 | 65 | 0 | 0.217 | 0.012 |
| `enum_requirements` | 20 | 0 | 0 | 20 | 0 | 0.153 | 0.060 |
| `enum_declaration` | 20 | 0 | 0 | 20 | 0 | 0.140 | 0.019 |
| `static_definition` | 7 | 0 | 0 | 7 | 0 | 0.034 | 0.007 |
| `trait_surface` | 266 | 6 | 0 | 2 | 0 | 0.016 | 0.009 |
| `public_export` | 2 | 0 | 0 | 2 | 0 | 0.009 | 0.005 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.007 | 0.004 |
| `conformance_dispatch` | 73 | 73 | 0 | 73 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 65 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 11 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 36 | 35 | 237.996 | 43.256 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 47 | 42 | 235.382 | 16.492 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 64 | 63 | 225.914 | 15.086 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 44 | 42 | 184.672 | 15.997 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.surface_compat }` | `` | 31 | 32 | 145.766 | 26.892 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 67 | 67 | 125.273 | 16.402 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 65 | 65 | 97.960 | 14.400 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 54 | 51 | 87.676 | 7.757 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 131 | 44 | 85.475 | 2.317 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.delegation }` | `` | 25 | 24 | 59.187 | 7.554 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 43 | 44 | 58.894 | 6.364 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 37 | 46 | 58.479 | 5.561 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.tracing }` | `` | 23 | 25 | 56.221 | 11.538 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 87 | 30 | 54.075 | 2.536 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 78 | 27 | 52.732 | 2.362 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 86 | 86 | 46.433 | 3.290 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 69 | 23 | 45.350 | 2.021 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 66 | 22 | 44.161 | 2.566 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: bench.bench }` | `` | 13 | 14 | 42.540 | 7.770 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: assertions }` | `` | 36 | 18 | 36.204 | 2.341 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 32 | 35 | 35.710 | 5.242 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 31 | 32 | 35.570 | 4.464 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 35 | 35 | 33.986 | 3.314 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 53 | 17 | 32.708 | 1.979 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 45 | 15 | 32.481 | 2.628 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 28 | 28 | 31.960 | 1.434 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 66 | 26 | 29.697 | 2.410 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 68 | 27 | 28.055 | 2.066 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 97 | 40 | 27.964 | 2.357 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.contracts }` | `` | 17 | 17 | 27.441 | 7.595 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: support.lru }` | `` | 42 | 14 | 26.814 | 1.940 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 47 | 16 | 26.755 | 2.595 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.tape }` | `` | 15 | 16 | 26.294 | 4.833 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.record }` | `` | 16 | 16 | 25.872 | 5.600 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 59 | 22 | 25.866 | 2.024 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 14 | 14 | 24.916 | 1.890 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 47 | 17 | 24.638 | 1.932 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 13 | 13 | 24.409 | 2.296 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 71 | 27 | 24.370 | 2.081 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 28 | 30 | 24.144 | 1.767 |

## Counters

| Counter | Value |
|---|---:|
| `type_normalization_calls` | 500,163 |
| `type_store_intern_requests` | 495,272 |
| `type_store_intern_hits` | 487,889 |
| `conformance_contributions_examined` | 199,140 |
| `flow_bindings_visited` | 34,079 |
| `conformance_bucket_reads` | 33,104 |
| `flow_fixpoint_entries_visited` | 23,734 |
| `type_relation_memo_misses` | 21,527 |
| `type_relation_pairs_evaluated` | 21,527 |
| `type_relation_steps` | 21,527 |
| `flow_fields_visited` | 15,187 |
| `type_relation_subtype_checks` | 13,632 |
| `relation_hit_assumption_hashes` | 11,560 |
| `type_substitution_nodes_visited` | 11,082 |
| `semantic_db_undo_dependency_entries` | 9,442 |
| `canonical_query.immutable_hits` | 7,781 |
| `type_store_intern_misses` | 7,383 |
| `flow_states_joined` | 6,983 |
| `canonical_query.total_rows_examined` | 5,937 |
| `semantic_db_undo_dependency_forward_entries` | 5,937 |
| `semantic_db_undo_product_entries` | 5,937 |
| `semantic_db_undo_query_state_entries` | 5,937 |
| `semantic_db_undo_last_known_good_entries` | 5,861 |
| `flow_widen_bindings_visited` | 3,631 |
| `flow_fixpoint_key_builds` | 3,542 |
| `semantic_db_undo_dependency_reverse_entries` | 3,505 |
| `flow_join_calls` | 3,350 |
| `canonical_query.ready_eligible` | 3,087 |
| `generic_conformance_proof_attempts` | 3,046 |
| `canonical_query.rejected` | 2,633 |
| `canonical_query_rejected_unsupported_query_kind` | 1,903 |
| `flow_facts_visited` | 1,798 |
| `generic_inference_constraints_visited` | 1,752 |
| `type_relation_assignability_checks` | 1,700 |
| `generic_inference_solve_calls` | 1,468 |
| `trait_surfaces_examined` | 1,310 |
| `generic_inference_constraints_generated` | 1,281 |
| `generic_conformance_proof_queries` | 1,002 |
| `flow_loop_probes` | 890 |
| `flow_widen_calls` | 881 |
| `generic_inference_sessions` | 713 |
| `canonical_query_rejected_negative_local_candidate_set` | 614 |
| `generic_inference_constraints_requeued` | 469 |
| `type_substitution_summary_computations` | 162 |
| `relation_scoped_cache_misses` | 133 |
| `type_substitution_nodes_rebuilt` | 122 |
| `semantic_reverse_closure_nodes_visited` | 99 |
| `semantic_db_undo_module_key_entries` | 93 |
| `relation_scoped_cache_hits` | 77 |
| `canonical_query_rejected_final_aggregate_mismatch` | 74 |
| `semantic_reverse_closure_seeds` | 73 |
| `generic_conformance_derived_proofs` | 46 |
| `canonical_query_rejected_mutable_dependency` | 42 |
| `semantic_reverse_closure_edges_considered` | 41 |
| `compiler_modules_lowered` | 17 |
| `type_substitution_summary_hits` | 14 |
| `inference_edge_evaluations` | 12 |
| `inference_edge_queue_pushes` | 12 |
| `inference_bound_elements_copied` | 4 |
| `inference_edge_dedup_skips` | 4 |
| `runtime_type_environment_intern_requests` | 4 |
| `runtime_type_environment_entries_created` | 3 |
| `type_substitution_subtrees_skipped` | 3 |
| `runtime_specialization_requests` | 2 |
| `runtime_binding_recipe_requests` | 1 |
| `runtime_specialization_cache_hits` | 1 |
| `runtime_specialization_cache_misses` | 1 |
| `runtime_type_adapter_constructions` | 1 |

## Distributions

| Distribution | Count | Sum | Max |
|---|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 3,046 | 3,781 | 3 |
| `generic_inference_constraints_per_solve` | 1,468 | 2,820 | 7 |
| `incremental_graph.dependencies_per_node` | 3,811 | 3,507 | 7 |
| `incremental_graph.dependency_conversion_ns` | 3,811 | 2,743,876,092 | 5,711,083 |
| `incremental_graph.node_capture_ns` | 3,811 | 6,756,325,772 | 7,002,709 |
| `incremental_graph.stable_query_key_ns` | 3,891 | 4,113,889,899 | 3,357,916 |
