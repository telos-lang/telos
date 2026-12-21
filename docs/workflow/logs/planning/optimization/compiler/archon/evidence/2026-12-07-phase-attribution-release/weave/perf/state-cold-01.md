# Archon performance report summary

- Run: `archon.check.weave.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **19,882.883 ms**
- Spans: **33**
- Query metric rows: **1250**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `compilation` | 2 | 9,392.970 | 9,392.970 | 7,734.069 |
| `package.incremental_graph` | 2 | 7,327.464 | 7,327.464 | 6,407.268 |
| `universe_artifact.section_validation` | 1 | 1,190.195 | 1,190.195 | 1,190.195 |
| `archon.root_action` | 1 | 17,776.031 | 744.308 | 17,776.031 |
| `archon.toolchain_load.universe` | 1 | 1,971.144 | 600.230 | 1,971.144 |
| `universe_artifact.relocation` | 1 | 125.470 | 125.470 | 125.470 |
| `package.dependency_admission` | 2 | 115.700 | 115.700 | 82.426 |
| `archon.command` | 1 | 19,882.867 | 77.235 | 19,882.867 |
| `package.capture.total` | 2 | 16,842.624 | 70.123 | 14,222.883 |
| `package.check` | 1 | 14,378.315 | 68.185 | 14,378.315 |
| `archon.toolchain_load.universe_digest` | 1 | 57.274 | 57.274 | 57.274 |
| `universe_artifact.container_validation` | 1 | 48.430 | 48.430 | 48.430 |
| `source_discovery` | 2 | 23.888 | 23.888 | 20.177 |
| `package.query_freeze` | 2 | 17.563 | 17.563 | 13.041 |
| `universe_artifact.file_read` | 1 | 6.817 | 6.817 | 6.817 |
| `package.dependency_fingerprints` | 2 | 6.038 | 6.038 | 4.212 |
| `package.graph_realization` | 1 | 4.820 | 4.820 | 4.820 |
| `package.documentation` | 2 | 4.578 | 4.578 | 3.504 |
| `archon.project_discovery` | 2 | 0.571 | 0.571 | 0.489 |
| `vm.kernel` | 1 | 0.394 | 0.394 | 0.394 |
| `archon.dependency_resolution` | 1 | 0.314 | 0.314 | 0.314 |
| `archon.toolchain_load.definition` | 1 | 0.224 | 0.224 | 0.224 |
| `archon.toolchain_load.total` | 1 | 2,028.717 | 0.075 | 2,028.717 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **19,882.867 ms**
- Recorder time outside root spans: **0.016 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 1144 | 15 | 0 | 1191 | 684 | 2,181.976 | 40.789 |
| `callable_declaration_contract` | 2210 | 1344 | 0 | 806 | 0 | 887.807 | 2.677 |
| `field_signature` | 132 | 0 | 0 | 132 | 0 | 239.188 | 2.485 |
| `generic_conformance` | 63 | 0 | 0 | 118 | 0 | 33.565 | 1.353 |
| `declaration_surface` | 222 | 0 | 0 | 222 | 10 | 17.277 | 1.132 |
| `linked_name` | 788 | 0 | 0 | 788 | 0 | 9.568 | 0.043 |
| `callable_signature` | 584 | 0 | 0 | 1317 | 511 | 7.249 | 0.035 |
| `effective_witness_route` | 116 | 58 | 0 | 58 | 0 | 6.822 | 0.177 |
| `source_formal_attachment` | 599 | 0 | 0 | 599 | 0 | 5.339 | 0.151 |
| `hierarchy_edge` | 188 | 0 | 0 | 188 | 0 | 2.004 | 0.078 |
| `unlinked_interface` | 65 | 0 | 0 | 65 | 0 | 1.980 | 0.249 |
| `callable_definition` | 374 | 116 | 0 | 258 | 0 | 1.566 | 0.014 |
| `module_behavior_route` | 169 | 0 | 0 | 169 | 0 | 1.505 | 0.025 |
| `declaration_shell` | 878 | 683 | 0 | 195 | 0 | 1.025 | 0.015 |
| `constructor_initialization` | 194 | 0 | 0 | 194 | 0 | 0.964 | 0.015 |
| `associated_surface` | 188 | 0 | 0 | 188 | 0 | 0.876 | 0.013 |
| `data_declaration` | 93 | 0 | 0 | 93 | 0 | 0.495 | 0.019 |
| `source_structure` | 65 | 0 | 0 | 65 | 0 | 0.389 | 0.019 |
| `module_static_bindings` | 260 | 195 | 0 | 65 | 0 | 0.329 | 0.014 |
| `linked_interface` | 1754 | 1689 | 0 | 65 | 0 | 0.241 | 0.010 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.238 | 0.101 |
| `parsed_module` | 65 | 0 | 0 | 65 | 0 | 0.215 | 0.009 |
| `module_static_binding_catalog` | 65 | 0 | 0 | 65 | 0 | 0.214 | 0.008 |
| `enum_declaration` | 20 | 0 | 0 | 20 | 0 | 0.139 | 0.021 |
| `enum_requirements` | 20 | 0 | 0 | 20 | 0 | 0.091 | 0.006 |
| `static_definition` | 7 | 0 | 0 | 7 | 0 | 0.034 | 0.007 |
| `trait_surface` | 266 | 6 | 0 | 2 | 0 | 0.015 | 0.008 |
| `public_export` | 2 | 0 | 0 | 2 | 0 | 0.010 | 0.006 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.006 | 0.003 |
| `conformance_dispatch` | 73 | 73 | 0 | 73 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 65 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 11 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 47 | 42 | 239.095 | 16.549 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 36 | 35 | 235.325 | 40.789 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 64 | 63 | 216.473 | 14.149 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 44 | 42 | 188.317 | 17.873 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.surface_compat }` | `` | 31 | 32 | 148.429 | 28.775 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 67 | 67 | 126.931 | 18.154 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 65 | 65 | 97.480 | 14.449 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 131 | 44 | 88.137 | 2.427 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 54 | 51 | 88.093 | 7.914 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.delegation }` | `` | 25 | 24 | 60.409 | 7.713 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 37 | 46 | 56.604 | 5.075 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 43 | 44 | 55.790 | 5.799 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 87 | 30 | 52.290 | 2.066 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 78 | 27 | 52.188 | 2.476 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.tracing }` | `` | 23 | 25 | 51.468 | 8.396 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 86 | 86 | 46.787 | 3.273 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: bench.bench }` | `` | 13 | 14 | 45.956 | 8.344 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 69 | 23 | 45.183 | 2.003 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 66 | 22 | 43.837 | 2.450 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 31 | 32 | 36.382 | 4.383 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 32 | 35 | 35.608 | 5.699 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 35 | 35 | 35.515 | 3.513 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: assertions }` | `` | 36 | 18 | 33.549 | 1.996 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 53 | 17 | 33.292 | 2.426 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 28 | 28 | 31.704 | 1.353 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 45 | 15 | 30.809 | 2.111 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 68 | 27 | 29.133 | 2.677 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 66 | 26 | 28.299 | 2.101 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.contracts }` | `` | 17 | 17 | 27.639 | 7.536 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 97 | 40 | 27.607 | 2.361 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 59 | 22 | 27.032 | 2.591 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: support.lru }` | `` | 42 | 14 | 26.861 | 1.993 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.tape }` | `` | 15 | 16 | 26.120 | 4.881 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 47 | 16 | 25.498 | 1.989 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.record }` | `` | 16 | 16 | 25.079 | 4.940 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 14 | 14 | 24.852 | 1.863 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 28 | 30 | 24.657 | 1.982 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 47 | 17 | 24.450 | 1.928 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 71 | 27 | 24.123 | 2.039 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 41 | 14 | 23.477 | 2.023 |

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

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 3,046 | 3,781 | 1.241 | 3 |
| `generic_inference_constraints_per_solve` | 1,468 | 2,820 | 1.921 | 7 |
