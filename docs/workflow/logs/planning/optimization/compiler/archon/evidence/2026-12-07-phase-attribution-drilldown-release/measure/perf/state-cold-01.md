# Archon performance report summary

- Run: `archon.check.measure.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **8,302.099 ms**
- Spans: **29**
- Query metric rows: **522**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 3,180.806 | 3,180.806 | 3,180.806 |
| `semantic.update.total` | 1 | 2,925.597 | 2,925.597 | 2,925.597 |
| `universe_artifact.section_validation` | 1 | 1,179.923 | 1,179.923 | 1,179.923 |
| `archon.toolchain_load.universe` | 1 | 1,923.778 | 566.580 | 1,923.778 |
| `universe_artifact.relocation` | 1 | 121.602 | 121.602 | 121.602 |
| `archon.command` | 1 | 8,302.083 | 94.353 | 8,302.083 |
| `archon.toolchain_load.universe_digest` | 1 | 53.822 | 53.822 | 53.822 |
| `universe_artifact.container_validation` | 1 | 48.922 | 48.922 | 48.922 |
| `package.check` | 1 | 6,229.364 | 37.477 | 6,229.364 |
| `semantic.session_init` | 1 | 19.818 | 19.818 | 19.818 |
| `package.capture.total` | 1 | 6,177.862 | 16.544 | 6,177.862 |
| `package.dependency_admission` | 1 | 14.024 | 14.024 | 14.024 |
| `package.executable_finalize` | 1 | 12.262 | 12.262 | 12.262 |
| `source_discovery` | 1 | 9.405 | 9.405 | 9.405 |
| `package.query_freeze` | 1 | 7.133 | 7.133 | 7.133 |
| `universe_artifact.file_read` | 1 | 6.751 | 6.751 | 6.751 |
| `package.dependency_fingerprints` | 1 | 1.999 | 1.999 | 1.999 |
| `package.documentation` | 1 | 1.474 | 1.474 | 1.474 |
| `compilation` | 1 | 2,940.682 | 1.468 | 2,940.682 |
| `link` | 1 | 1.355 | 1.355 | 1.355 |
| `archon.project_discovery` | 2 | 0.479 | 0.479 | 0.406 |
| `archon.dependency_resolution` | 1 | 0.157 | 0.157 | 0.157 |
| `archon.toolchain_load.total` | 1 | 1,977.714 | 0.057 | 1,977.714 |
| `archon.toolchain_load.definition` | 1 | 0.057 | 0.057 | 0.057 |
| `archon.root_action` | 1 | 6,229.380 | 0.016 | 6,229.380 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `package.incremental_graph` | 1 | 3,180.807 | 0.001 | 3,180.807 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **8,302.083 ms**
- Recorder time outside root spans: **0.016 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 326 | 4 | 0 | 609 | 320 | 185.352 | 2.876 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 25.068 | 0.921 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 23.534 | 0.487 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 16.342 | 10.807 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 5.028 | 5.028 |
| `source_formal_attachment` | 326 | 0 | 0 | 326 | 0 | 2.765 | 0.060 |
| `callable_definition` | 636 | 320 | 0 | 316 | 0 | 2.516 | 0.049 |
| `linked_name` | 186 | 0 | 0 | 186 | 0 | 2.292 | 0.034 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.695 | 0.026 |
| `module_behavior_route` | 146 | 0 | 0 | 146 | 0 | 1.221 | 0.022 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.144 | 0.140 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.140 | 0.099 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 1.071 | 0.320 |
| `module_static_bindings` | 148 | 100 | 0 | 48 | 11 | 0.574 | 0.036 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.528 | 0.078 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.380 | 0.014 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.375 | 0.017 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.273 | 0.012 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.268 | 0.009 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.256 | 0.022 |
| `source_structure` | 37 | 0 | 0 | 37 | 0 | 0.215 | 0.014 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.150 | 0.009 |
| `linked_interface` | 432 | 395 | 0 | 37 | 0 | 0.147 | 0.009 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.145 | 0.021 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.124 | 0.124 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.049 | 0.007 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.010 | 0.010 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.008 | 0.008 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.008 | 0.008 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 45.485 | 1.014 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 40.720 | 2.876 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 28.500 | 2.035 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 18.568 | 0.340 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 13.554 | 10.807 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 18 | 36 | 10.875 | 2.100 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 15 | 28 | 10.357 | 1.279 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 16 | 31 | 8.696 | 1.471 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 29 | 8.375 | 1.352 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 18 | 30 | 6.779 | 0.622 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 10 | 19 | 6.485 | 1.136 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 6.259 | 0.907 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 6.004 | 0.439 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 7 | 13 | 5.729 | 1.455 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 5.495 | 0.687 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 5.028 | 5.028 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.569 | 1.482 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 7 | 11 | 4.146 | 0.869 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.032 | 0.921 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.580 | 0.487 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.approximate }` | `` | 3 | 6 | 2.693 | 1.136 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 2.510 | 0.509 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.prefix }` | `` | 2 | 4 | 1.942 | 1.055 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 248 | 123 | 1.152 | 0.049 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.095 | 0.099 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 124 | 124 | 0.909 | 0.014 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.795 | 0.036 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 49 | 49 | 0.671 | 0.028 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.670 | 0.157 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.593 | 0.128 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.573 | 0.015 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 53 | 53 | 0.474 | 0.015 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 48 | 48 | 0.431 | 0.017 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.370 | 0.131 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.367 | 0.029 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 109 | 54 | 0.356 | 0.013 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.336 | 0.034 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 1 | 1 | 0.320 | 0.320 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.314 | 0.030 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 4 | 2 | 0.293 | 0.167 |

## Counters

| Counter | Value |
|---|---:|
| `type_store_intern_requests` | 46,999 |
| `type_store_intern_hits` | 43,370 |
| `conformance_contributions_examined` | 40,912 |
| `type_normalization_calls` | 14,446 |
| `conformance_bucket_reads` | 8,576 |
| `type_relation_memo_misses` | 5,087 |
| `type_relation_pairs_evaluated` | 5,087 |
| `type_relation_steps` | 5,087 |
| `semantic_db_undo_dependency_entries` | 4,669 |
| `type_store_intern_misses` | 3,629 |
| `canonical_query.immutable_hits` | 3,303 |
| `type_relation_subtype_checks` | 3,200 |
| `canonical_query.total_rows_examined` | 3,015 |
| `semantic_db_undo_dependency_forward_entries` | 3,015 |
| `semantic_db_undo_product_entries` | 3,015 |
| `semantic_db_undo_query_state_entries` | 3,015 |
| `semantic_db_undo_last_known_good_entries` | 2,978 |
| `type_substitution_nodes_visited` | 2,166 |
| `semantic_db_undo_dependency_reverse_entries` | 1,654 |
| `relation_hit_assumption_hashes` | 1,541 |
| `canonical_query.ready_eligible` | 1,481 |
| `canonical_query.rejected` | 1,355 |
| `trait_surfaces_examined` | 1,339 |
| `generic_conformance_proof_attempts` | 1,306 |
| `generic_conformance_proof_queries` | 1,174 |
| `canonical_query_rejected_unsupported_query_kind` | 892 |
| `flow_bindings_visited` | 813 |
| `generic_inference_constraints_visited` | 558 |
| `canonical_query_rejected_negative_local_candidate_set` | 448 |
| `generic_inference_constraints_generated` | 336 |
| `generic_inference_solve_calls` | 305 |
| `flow_states_joined` | 254 |
| `generic_inference_constraints_requeued` | 222 |
| `flow_facts_visited` | 207 |
| `generic_inference_sessions` | 192 |
| `type_relation_assignability_checks` | 191 |
| `flow_fixpoint_entries_visited` | 178 |
| `semantic_reverse_closure_nodes_visited` | 166 |
| `semantic_reverse_closure_seeds` | 158 |
| `flow_join_calls` | 127 |
| `generic_conformance_derived_proofs` | 112 |
| `type_substitution_nodes_rebuilt` | 82 |
| `flow_fixpoint_key_builds` | 44 |
| `semantic_db_undo_module_key_entries` | 44 |
| `flow_widen_bindings_visited` | 40 |
| `semantic_reverse_closure_edges_considered` | 18 |
| `flow_loop_probes` | 12 |
| `flow_widen_calls` | 10 |
| `canonical_query_rejected_mutable_dependency` | 9 |
| `canonical_query_rejected_final_aggregate_mismatch` | 6 |
| `type_substitution_summary_computations` | 2 |

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 1,866 | 1,211.245 | 649.113 | 6.775 |
| `incremental_graph.node_capture_ns` | 1,866 | 3,156.957 | 1,691.831 | 11.646 |
| `incremental_graph.stable_query_key_ns` | 1,871 | 1,950.632 | 1,042.561 | 11.642 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,306 | 1,418 | 1.086 | 2 |
| `generic_inference_constraints_per_solve` | 305 | 523 | 1.715 | 5 |
| `incremental_graph.dependencies_per_node` | 1,866 | 1,171 | 0.628 | 6 |
