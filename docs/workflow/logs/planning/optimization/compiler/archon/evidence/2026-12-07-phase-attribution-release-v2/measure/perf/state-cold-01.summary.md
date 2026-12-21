# Archon performance report summary

- Run: `archon.check.measure.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **8,717.317 ms**
- Spans: **29**
- Query metric rows: **522**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 3,295.078 | 3,295.078 | 3,295.078 |
| `semantic.update.total` | 1 | 2,980.320 | 2,980.320 | 2,980.320 |
| `universe_artifact.section_validation` | 1 | 1,245.695 | 1,245.695 | 1,245.695 |
| `archon.toolchain_load.universe` | 1 | 2,179.264 | 580.767 | 2,179.264 |
| `universe_artifact.relocation` | 1 | 296.749 | 296.749 | 296.749 |
| `archon.command` | 1 | 8,717.311 | 81.791 | 8,717.311 |
| `archon.toolchain_load.universe_digest` | 1 | 54.751 | 54.751 | 54.751 |
| `universe_artifact.container_validation` | 1 | 49.504 | 49.504 | 49.504 |
| `package.check` | 1 | 6,400.296 | 38.945 | 6,400.296 |
| `semantic.session_init` | 1 | 19.193 | 19.193 | 19.193 |
| `package.capture.total` | 1 | 6,347.723 | 17.645 | 6,347.723 |
| `package.dependency_admission` | 1 | 13.626 | 13.626 | 13.626 |
| `package.executable_finalize` | 1 | 11.978 | 11.978 | 11.978 |
| `source_discovery` | 1 | 10.009 | 10.009 | 10.009 |
| `package.query_freeze` | 1 | 7.128 | 7.128 | 7.128 |
| `universe_artifact.file_read` | 1 | 6.548 | 6.548 | 6.548 |
| `package.dependency_fingerprints` | 1 | 2.116 | 2.116 | 2.116 |
| `compilation` | 1 | 2,995.162 | 1.509 | 2,995.162 |
| `package.documentation` | 1 | 1.392 | 1.392 | 1.392 |
| `link` | 1 | 1.356 | 1.356 | 1.356 |
| `archon.project_discovery` | 2 | 0.581 | 0.581 | 0.475 |
| `archon.dependency_resolution` | 1 | 0.332 | 0.332 | 0.332 |
| `archon.toolchain_load.definition` | 1 | 0.208 | 0.208 | 0.208 |
| `archon.toolchain_load.total` | 1 | 2,234.296 | 0.074 | 2,234.296 |
| `archon.root_action` | 1 | 6,400.311 | 0.015 | 6,400.311 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `package.incremental_graph` | 1 | 3,295.079 | 0.001 | 3,295.079 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **8,717.311 ms**
- Recorder time outside root spans: **0.006 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 326 | 4 | 0 | 609 | 320 | 193.288 | 2.488 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 26.774 | 1.320 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 23.610 | 0.657 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 7.653 | 2.559 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 5.182 | 5.182 |
| `source_formal_attachment` | 326 | 0 | 0 | 326 | 0 | 2.827 | 0.039 |
| `callable_definition` | 636 | 320 | 0 | 316 | 0 | 2.292 | 0.028 |
| `linked_name` | 186 | 0 | 0 | 186 | 0 | 2.280 | 0.037 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.669 | 0.021 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.237 | 0.097 |
| `module_behavior_route` | 146 | 0 | 0 | 146 | 0 | 1.203 | 0.024 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.056 | 0.132 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.860 | 0.180 |
| `module_static_bindings` | 148 | 100 | 0 | 48 | 11 | 0.635 | 0.040 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.506 | 0.065 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.351 | 0.016 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.346 | 0.010 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.263 | 0.008 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.253 | 0.021 |
| `source_structure` | 37 | 0 | 0 | 37 | 0 | 0.252 | 0.026 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.247 | 0.009 |
| `linked_interface` | 432 | 395 | 0 | 37 | 0 | 0.150 | 0.012 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.140 | 0.011 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.138 | 0.017 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.107 | 0.107 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.045 | 0.007 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.031 | 0.031 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 47.491 | 1.053 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 41.524 | 2.488 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 29.043 | 2.059 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 18.728 | 0.452 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 18 | 36 | 11.793 | 2.020 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 15 | 28 | 11.301 | 1.409 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 29 | 9.229 | 1.438 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 16 | 31 | 8.965 | 1.430 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 7.400 | 1.320 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 10 | 19 | 7.073 | 0.985 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 7 | 13 | 6.494 | 1.780 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 18 | 30 | 6.287 | 0.591 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 6.118 | 0.568 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 5.200 | 0.586 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 5.182 | 5.182 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 5.045 | 1.855 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 4.834 | 2.559 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.595 | 1.073 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 7 | 11 | 4.469 | 0.891 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.604 | 0.657 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.approximate }` | `` | 3 | 6 | 2.854 | 1.264 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 2.579 | 0.534 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.prefix }` | `` | 2 | 4 | 1.722 | 0.913 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.176 | 0.097 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 248 | 123 | 0.928 | 0.028 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 124 | 124 | 0.923 | 0.039 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.888 | 0.054 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.760 | 0.181 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 49 | 49 | 0.608 | 0.024 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.607 | 0.021 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.567 | 0.123 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 53 | 53 | 0.533 | 0.016 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 48 | 48 | 0.413 | 0.018 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 109 | 54 | 0.370 | 0.016 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.363 | 0.029 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.358 | 0.032 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.336 | 0.118 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.335 | 0.034 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.285 | 0.013 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 4 | 2 | 0.260 | 0.137 |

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

## Distributions

| Distribution | Count | Sum | Max |
|---|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,306 | 1,418 | 2 |
| `generic_inference_constraints_per_solve` | 305 | 523 | 5 |
| `incremental_graph.dependencies_per_node` | 1,866 | 1,171 | 6 |
| `incremental_graph.dependency_conversion_ns` | 1,866 | 1,258,781,037 | 18,097,834 |
| `incremental_graph.node_capture_ns` | 1,866 | 3,271,162,442 | 19,167,875 |
| `incremental_graph.stable_query_key_ns` | 1,871 | 2,016,584,579 | 14,666,125 |
