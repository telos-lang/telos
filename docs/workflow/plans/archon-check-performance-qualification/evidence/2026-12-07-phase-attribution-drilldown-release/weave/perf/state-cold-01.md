# Archon performance report summary

- Run: `archon.check.weave.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **22,531.133 ms**
- Spans: **43**
- Query metric rows: **1250**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.total` | 2 | 10,741.587 | 10,741.587 | 8,927.501 |
| `incremental_graph.canonicalization` | 2 | 8,424.491 | 8,424.491 | 7,376.065 |
| `universe_artifact.section_validation` | 1 | 1,239.537 | 1,239.537 | 1,239.537 |
| `archon.root_action` | 1 | 20,345.796 | 834.696 | 20,345.796 |
| `archon.toolchain_load.universe` | 1 | 2,016.967 | 590.906 | 2,016.967 |
| `universe_artifact.relocation` | 1 | 127.961 | 127.961 | 127.961 |
| `archon.command` | 1 | 22,531.127 | 109.462 | 22,531.127 |
| `package.dependency_admission` | 2 | 101.343 | 101.343 | 87.489 |
| `package.check` | 1 | 16,582.000 | 71.832 | 16,582.000 |
| `archon.toolchain_load.universe_digest` | 1 | 57.899 | 57.899 | 57.899 |
| `universe_artifact.container_validation` | 1 | 51.557 | 51.557 | 51.557 |
| `semantic.session_init` | 2 | 39.920 | 39.920 | 20.810 |
| `package.capture.total` | 2 | 19,332.992 | 37.180 | 16,418.172 |
| `package.executable_finalize` | 2 | 28.157 | 28.157 | 21.748 |
| `source_discovery` | 2 | 23.680 | 23.680 | 20.132 |
| `package.query_freeze` | 2 | 19.470 | 19.470 | 14.118 |
| `universe_artifact.file_read` | 1 | 7.006 | 7.006 | 7.006 |
| `package.dependency_fingerprints` | 2 | 6.985 | 6.985 | 4.589 |
| `package.documentation` | 2 | 4.839 | 4.839 | 3.662 |
| `package.graph_realization` | 1 | 4.507 | 4.507 | 4.507 |
| `link` | 2 | 3.540 | 3.540 | 2.829 |
| `compilation` | 2 | 10,776.423 | 3.140 | 8,954.425 |
| `archon.project_discovery` | 2 | 0.448 | 0.448 | 0.347 |
| `vm.kernel` | 1 | 0.426 | 0.426 | 0.426 |
| `archon.dependency_resolution` | 1 | 0.255 | 0.255 | 0.255 |
| `archon.toolchain_load.definition` | 1 | 0.231 | 0.231 | 0.231 |
| `archon.toolchain_load.total` | 1 | 2,075.166 | 0.069 | 2,075.166 |
| `package.incremental_graph` | 2 | 8,424.494 | 0.002 | 7,376.066 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **22,531.127 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1144 | 15 | 0 | 1191 | 684 | 2,451.222 | 46.302 |
| `callable_declaration_contract` | 2210 | 1344 | 0 | 806 | 0 | 1,169.757 | 30.414 |
| `field_signature` | 132 | 0 | 0 | 132 | 0 | 277.995 | 8.748 |
| `generic_conformance` | 63 | 0 | 0 | 118 | 0 | 39.629 | 2.174 |
| `declaration_surface` | 222 | 0 | 0 | 222 | 10 | 21.071 | 1.174 |
| `linked_name` | 788 | 0 | 0 | 788 | 0 | 18.420 | 5.502 |
| `callable_signature` | 584 | 0 | 0 | 1317 | 511 | 9.354 | 0.195 |
| `effective_witness_route` | 116 | 58 | 0 | 58 | 0 | 7.560 | 0.292 |
| `source_formal_attachment` | 599 | 0 | 0 | 599 | 0 | 6.100 | 0.216 |
| `unlinked_interface` | 65 | 0 | 0 | 65 | 0 | 2.748 | 0.622 |
| `hierarchy_edge` | 188 | 0 | 0 | 188 | 0 | 1.997 | 0.069 |
| `callable_definition` | 374 | 116 | 0 | 258 | 0 | 1.955 | 0.063 |
| `module_behavior_route` | 169 | 0 | 0 | 169 | 0 | 1.759 | 0.032 |
| `constructor_initialization` | 194 | 0 | 0 | 194 | 0 | 1.405 | 0.168 |
| `declaration_shell` | 878 | 683 | 0 | 195 | 0 | 1.030 | 0.034 |
| `associated_surface` | 188 | 0 | 0 | 188 | 0 | 0.892 | 0.012 |
| `data_declaration` | 93 | 0 | 0 | 93 | 0 | 0.670 | 0.109 |
| `source_structure` | 65 | 0 | 0 | 65 | 0 | 0.516 | 0.030 |
| `module_static_bindings` | 260 | 195 | 0 | 65 | 0 | 0.326 | 0.020 |
| `parsed_module` | 65 | 0 | 0 | 65 | 0 | 0.304 | 0.031 |
| `linked_interface` | 1754 | 1689 | 0 | 65 | 0 | 0.244 | 0.012 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.238 | 0.095 |
| `module_static_binding_catalog` | 65 | 0 | 0 | 65 | 0 | 0.234 | 0.009 |
| `enum_declaration` | 20 | 0 | 0 | 20 | 0 | 0.148 | 0.018 |
| `enum_requirements` | 20 | 0 | 0 | 20 | 0 | 0.138 | 0.031 |
| `static_definition` | 7 | 0 | 0 | 7 | 0 | 0.037 | 0.008 |
| `trait_surface` | 266 | 6 | 0 | 2 | 0 | 0.024 | 0.015 |
| `public_export` | 2 | 0 | 0 | 2 | 0 | 0.010 | 0.005 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.006 | 0.004 |
| `conformance_dispatch` | 73 | 73 | 0 | 73 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 65 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 11 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 36 | 35 | 271.410 | 46.302 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 47 | 42 | 264.950 | 18.288 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 64 | 63 | 238.024 | 15.441 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 44 | 42 | 195.713 | 18.319 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.surface_compat }` | `` | 31 | 32 | 172.138 | 30.613 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 67 | 67 | 153.206 | 19.464 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 68 | 27 | 105.434 | 30.414 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 65 | 65 | 105.410 | 16.230 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 54 | 51 | 95.572 | 8.539 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 131 | 44 | 94.763 | 3.051 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.delegation }` | `` | 25 | 24 | 71.204 | 9.671 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 37 | 46 | 63.819 | 5.626 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 43 | 44 | 63.811 | 7.479 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: bench.bench }` | `` | 13 | 14 | 62.418 | 13.935 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.tracing }` | `` | 23 | 25 | 58.039 | 9.409 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 86 | 86 | 55.814 | 3.745 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 69 | 23 | 55.721 | 3.330 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 87 | 30 | 55.580 | 2.657 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 66 | 22 | 55.098 | 3.152 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 78 | 27 | 54.230 | 2.354 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.surface_compat }` | `` | 46 | 18 | 47.718 | 15.742 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 66 | 26 | 46.867 | 8.058 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 31 | 32 | 40.870 | 5.502 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 32 | 35 | 39.817 | 6.741 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 41 | 14 | 39.747 | 15.233 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 35 | 35 | 38.559 | 3.728 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 28 | 28 | 37.347 | 2.174 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 45 | 15 | 37.312 | 3.804 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 53 | 17 | 36.806 | 2.424 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: assertions }` | `` | 36 | 18 | 36.715 | 2.400 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.record }` | `` | 51 | 19 | 33.594 | 15.265 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 97 | 40 | 30.721 | 2.602 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 47 | 16 | 30.365 | 2.758 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: support.lru }` | `` | 42 | 14 | 30.325 | 2.541 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.contracts }` | `` | 17 | 17 | 29.661 | 8.135 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.tape }` | `` | 15 | 16 | 29.470 | 5.809 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.record }` | `` | 16 | 16 | 29.205 | 6.917 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 59 | 22 | 29.019 | 2.547 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.tracing }` | `` | 38 | 13 | 28.946 | 4.046 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 71 | 27 | 28.193 | 3.058 |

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

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 3,811 | 3,264.461 | 856.589 | 60.578 |
| `incremental_graph.node_capture_ns` | 3,811 | 7,842.844 | 2,057.949 | 68.343 |
| `incremental_graph.stable_query_key_ns` | 3,891 | 4,686.648 | 1,204.484 | 23.537 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 3,046 | 3,781 | 1.241 | 3 |
| `generic_inference_constraints_per_solve` | 1,468 | 2,820 | 1.921 | 7 |
| `incremental_graph.dependencies_per_node` | 3,811 | 3,507 | 0.920 | 7 |
