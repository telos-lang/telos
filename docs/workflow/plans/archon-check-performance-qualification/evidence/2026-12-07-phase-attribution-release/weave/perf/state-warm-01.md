# Archon performance report summary

- Run: `archon.check.weave.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **16,295.311 ms**
- Spans: **24**
- Query metric rows: **923**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `compilation` | 1 | 7,609.457 | 7,609.457 | 7,609.457 |
| `package.incremental_graph` | 1 | 6,319.116 | 6,319.116 | 6,319.116 |
| `universe_artifact.section_validation` | 1 | 1,193.399 | 1,193.399 | 1,193.399 |
| `archon.toolchain_load.universe` | 1 | 1,912.711 | 541.441 | 1,912.711 |
| `archon.root_action` | 1 | 14,290.579 | 124.004 | 14,290.579 |
| `universe_artifact.relocation` | 1 | 123.030 | 123.030 | 123.030 |
| `package.dependency_admission` | 1 | 83.197 | 83.197 | 83.197 |
| `package.check` | 1 | 14,166.575 | 72.389 | 14,166.575 |
| `archon.toolchain_load.universe_digest` | 1 | 53.283 | 53.283 | 53.283 |
| `universe_artifact.container_validation` | 1 | 48.469 | 48.469 | 48.469 |
| `package.capture.total` | 1 | 14,006.393 | 43.063 | 14,006.393 |
| `archon.command` | 1 | 16,295.300 | 38.142 | 16,295.300 |
| `source_discovery` | 1 | 14.363 | 14.363 | 14.363 |
| `package.query_freeze` | 1 | 12.708 | 12.708 | 12.708 |
| `universe_artifact.file_read` | 1 | 6.371 | 6.371 | 6.371 |
| `package.graph_realization` | 1 | 4.595 | 4.595 | 4.595 |
| `package.dependency_fingerprints` | 1 | 4.253 | 4.253 | 4.253 |
| `package.documentation` | 1 | 3.434 | 3.434 | 3.434 |
| `archon.project_discovery` | 2 | 0.324 | 0.324 | 0.216 |
| `archon.dependency_resolution` | 1 | 0.142 | 0.142 | 0.142 |
| `archon.toolchain_load.total` | 1 | 1,966.112 | 0.096 | 1,966.112 |
| `archon.toolchain_load.definition` | 1 | 0.024 | 0.024 | 0.024 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **16,295.300 ms**
- Recorder time outside root spans: **0.011 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 894 | 15 | 0 | 915 | 540 | 1,871.233 | 39.556 |
| `callable_declaration_contract` | 1554 | 973 | 0 | 531 | 0 | 683.589 | 2.596 |
| `field_signature` | 106 | 0 | 0 | 106 | 0 | 193.760 | 2.399 |
| `generic_conformance` | 56 | 0 | 0 | 107 | 0 | 31.028 | 1.351 |
| `declaration_surface` | 135 | 0 | 0 | 135 | 3 | 14.854 | 1.155 |
| `linked_name` | 586 | 0 | 0 | 586 | 0 | 7.551 | 0.040 |
| `effective_witness_route` | 96 | 48 | 0 | 48 | 0 | 5.670 | 0.179 |
| `callable_signature` | 390 | 0 | 0 | 909 | 378 | 5.056 | 0.032 |
| `source_formal_attachment` | 448 | 0 | 0 | 448 | 0 | 4.996 | 0.214 |
| `unlinked_interface` | 48 | 0 | 0 | 48 | 0 | 1.625 | 0.297 |
| `hierarchy_edge` | 120 | 0 | 0 | 120 | 0 | 1.515 | 0.061 |
| `callable_definition` | 245 | 86 | 0 | 159 | 0 | 1.040 | 0.014 |
| `module_behavior_route` | 88 | 0 | 0 | 88 | 0 | 0.811 | 0.020 |
| `declaration_shell` | 669 | 542 | 0 | 127 | 0 | 0.737 | 0.014 |
| `constructor_initialization` | 124 | 0 | 0 | 124 | 0 | 0.712 | 0.018 |
| `associated_surface` | 120 | 0 | 0 | 120 | 0 | 0.642 | 0.012 |
| `source_structure` | 48 | 0 | 0 | 48 | 0 | 0.391 | 0.019 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.327 | 0.099 |
| `data_declaration` | 46 | 0 | 0 | 46 | 0 | 0.293 | 0.017 |
| `module_static_bindings` | 192 | 144 | 0 | 48 | 0 | 0.284 | 0.027 |
| `linked_interface` | 1296 | 1248 | 0 | 48 | 0 | 0.203 | 0.013 |
| `module_static_binding_catalog` | 48 | 0 | 0 | 48 | 0 | 0.185 | 0.009 |
| `parsed_module` | 48 | 0 | 0 | 48 | 0 | 0.182 | 0.011 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.051 | 0.009 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.038 | 0.006 |
| `static_definition` | 7 | 0 | 0 | 7 | 0 | 0.033 | 0.007 |
| `trait_surface` | 221 | 6 | 0 | 2 | 0 | 0.022 | 0.014 |
| `public_export` | 2 | 0 | 0 | 2 | 0 | 0.013 | 0.009 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.006 | 0.004 |
| `conformance_dispatch` | 56 | 56 | 0 | 56 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 48 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 7 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 36 | 35 | 245.619 | 39.556 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 47 | 42 | 232.174 | 15.324 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 64 | 63 | 209.872 | 13.212 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 44 | 42 | 180.308 | 16.231 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.surface_compat }` | `` | 31 | 32 | 144.726 | 26.788 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 67 | 67 | 122.232 | 15.470 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 131 | 44 | 85.811 | 2.376 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 54 | 51 | 83.908 | 7.389 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.delegation }` | `` | 25 | 24 | 61.382 | 7.922 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 43 | 44 | 54.854 | 5.695 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.tracing }` | `` | 23 | 25 | 52.918 | 9.040 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.multimethod }` | `` | 87 | 30 | 52.673 | 2.084 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 86 | 86 | 46.833 | 3.343 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.mirror }` | `` | 69 | 23 | 45.126 | 2.019 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: bench.bench }` | `` | 13 | 14 | 43.243 | 8.720 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.method_index }` | `` | 66 | 22 | 42.465 | 2.074 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 31 | 32 | 36.545 | 4.650 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 32 | 35 | 35.846 | 5.931 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 53 | 17 | 34.002 | 2.302 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.histogram }` | `` | 35 | 35 | 33.801 | 3.297 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.type_text }` | `` | 45 | 15 | 30.844 | 2.094 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.snapshot }` | `` | 68 | 27 | 29.325 | 2.596 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 26 | 26 | 29.231 | 1.351 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.retry }` | `` | 66 | 26 | 28.209 | 2.061 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.doubles }` | `` | 59 | 22 | 27.393 | 2.498 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.contracts }` | `` | 17 | 17 | 26.881 | 7.419 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: support.lru }` | `` | 42 | 14 | 26.700 | 1.940 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 47 | 16 | 25.518 | 2.019 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: testing.tape }` | `` | 15 | 16 | 25.498 | 4.832 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: fixtures.domain }` | `` | 14 | 14 | 24.997 | 1.902 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.record }` | `` | 16 | 16 | 24.662 | 5.042 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.registry }` | `` | 47 | 17 | 24.633 | 1.925 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.memoize }` | `` | 71 | 27 | 24.200 | 2.020 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 41 | 14 | 23.418 | 2.002 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 13 | 13 | 23.318 | 1.851 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.limiter }` | `` | 28 | 30 | 23.288 | 1.745 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: dispatch.delegation }` | `` | 33 | 11 | 22.298 | 2.385 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: intercept.breaker }` | `` | 26 | 27 | 21.127 | 1.945 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: support.lru }` | `` | 28 | 28 | 21.126 | 4.655 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2309640478)), path: mirror.surface_compat }` | `` | 46 | 18 | 20.341 | 2.076 |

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

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 2,960 | 3,673 | 1.241 | 3 |
| `generic_inference_constraints_per_solve` | 1,067 | 1,942 | 1.820 | 7 |
