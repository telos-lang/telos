# Archon performance report summary

- Run: `archon.check.measure.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **8,359.056 ms**
- Spans: **29**
- Query metric rows: **522**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 3,213.662 | 3,213.662 | 3,213.662 |
| `semantic.update.total` | 1 | 2,947.221 | 2,947.221 | 2,947.221 |
| `universe_artifact.section_validation` | 1 | 1,224.840 | 1,224.840 | 1,224.840 |
| `archon.toolchain_load.universe` | 1 | 1,962.122 | 543.828 | 1,962.122 |
| `universe_artifact.relocation` | 1 | 123.252 | 123.252 | 123.252 |
| `archon.command` | 1 | 8,359.051 | 63.945 | 8,359.051 |
| `universe_artifact.container_validation` | 1 | 63.258 | 63.258 | 63.258 |
| `archon.toolchain_load.universe_digest` | 1 | 54.135 | 54.135 | 54.135 |
| `package.check` | 1 | 6,278.296 | 36.683 | 6,278.296 |
| `semantic.session_init` | 1 | 19.631 | 19.631 | 19.631 |
| `package.capture.total` | 1 | 6,228.182 | 15.529 | 6,228.182 |
| `package.dependency_admission` | 1 | 13.430 | 13.430 | 13.430 |
| `package.executable_finalize` | 1 | 12.277 | 12.277 | 12.277 |
| `package.query_freeze` | 1 | 7.446 | 7.446 | 7.446 |
| `universe_artifact.file_read` | 1 | 6.944 | 6.944 | 6.944 |
| `source_discovery` | 1 | 5.963 | 5.963 | 5.963 |
| `package.dependency_fingerprints` | 1 | 2.035 | 2.035 | 2.035 |
| `compilation` | 1 | 2,962.440 | 1.525 | 2,962.440 |
| `package.documentation` | 1 | 1.474 | 1.474 | 1.474 |
| `link` | 1 | 1.417 | 1.417 | 1.417 |
| `archon.project_discovery` | 2 | 0.289 | 0.289 | 0.221 |
| `archon.dependency_resolution` | 1 | 0.140 | 0.140 | 0.140 |
| `archon.toolchain_load.total` | 1 | 2,016.367 | 0.073 | 2,016.367 |
| `archon.toolchain_load.definition` | 1 | 0.037 | 0.037 | 0.037 |
| `archon.root_action` | 1 | 6,278.311 | 0.015 | 6,278.311 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `package.incremental_graph` | 1 | 3,213.663 | 0.001 | 3,213.663 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **8,359.051 ms**
- Recorder time outside root spans: **0.005 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 326 | 4 | 0 | 609 | 320 | 191.775 | 2.492 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 27.532 | 1.083 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 23.283 | 0.651 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 8.960 | 3.608 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 5.212 | 5.212 |
| `source_formal_attachment` | 326 | 0 | 0 | 326 | 0 | 2.912 | 0.022 |
| `linked_name` | 186 | 0 | 0 | 186 | 0 | 2.171 | 0.039 |
| `callable_definition` | 636 | 320 | 0 | 316 | 0 | 2.127 | 0.045 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.614 | 0.019 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.273 | 0.094 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.244 | 0.264 |
| `module_behavior_route` | 146 | 0 | 0 | 146 | 0 | 1.140 | 0.017 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.851 | 0.202 |
| `module_static_bindings` | 148 | 100 | 0 | 48 | 11 | 0.552 | 0.035 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.520 | 0.073 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.410 | 0.068 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.326 | 0.019 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.282 | 0.014 |
| `source_structure` | 37 | 0 | 0 | 37 | 0 | 0.280 | 0.023 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.252 | 0.022 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.250 | 0.010 |
| `linked_interface` | 432 | 395 | 0 | 37 | 0 | 0.167 | 0.013 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.156 | 0.012 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.134 | 0.017 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.096 | 0.096 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.051 | 0.007 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.015 | 0.015 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.006 | 0.006 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 50.228 | 1.093 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 40.240 | 2.492 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 27.233 | 1.912 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 18.406 | 0.651 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 18 | 36 | 11.829 | 2.448 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 15 | 28 | 10.130 | 1.285 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 29 | 9.853 | 1.572 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 16 | 31 | 9.381 | 1.566 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 7.772 | 1.083 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 18 | 30 | 6.848 | 0.766 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 10 | 19 | 6.439 | 0.877 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 7 | 13 | 6.321 | 1.483 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 6.299 | 3.608 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 6.060 | 0.493 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 5.212 | 5.212 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 5.177 | 0.712 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.556 | 1.568 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.407 | 1.000 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 7 | 11 | 3.955 | 0.732 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.372 | 0.505 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 3.148 | 0.639 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.approximate }` | `` | 3 | 6 | 3.003 | 1.362 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.prefix }` | `` | 2 | 4 | 1.761 | 0.915 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.211 | 0.094 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 124 | 124 | 0.945 | 0.022 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.849 | 0.173 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.813 | 0.029 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 248 | 123 | 0.812 | 0.024 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.585 | 0.016 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.575 | 0.130 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 53 | 53 | 0.561 | 0.017 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 49 | 49 | 0.534 | 0.034 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.480 | 0.251 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 109 | 54 | 0.396 | 0.045 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 48 | 48 | 0.353 | 0.012 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.336 | 0.031 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.331 | 0.029 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.331 | 0.029 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.288 | 0.013 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.283 | 0.024 |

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
| `incremental_graph.dependency_conversion_ns` | 1,866 | 1,255.077 | 672.603 | 14.491 |
| `incremental_graph.node_capture_ns` | 1,866 | 3,191.120 | 1,710.140 | 15.982 |
| `incremental_graph.stable_query_key_ns` | 1,871 | 1,940.418 | 1,037.102 | 3.759 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,306 | 1,418 | 1.086 | 2 |
| `generic_inference_constraints_per_solve` | 305 | 523 | 1.715 | 5 |
| `incremental_graph.dependencies_per_node` | 1,866 | 1,171 | 0.628 | 6 |
