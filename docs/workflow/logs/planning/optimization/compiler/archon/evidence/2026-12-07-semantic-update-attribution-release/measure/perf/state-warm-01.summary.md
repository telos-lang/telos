# Archon performance report summary

- Run: `archon.check.measure.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **8,467.433 ms**
- Spans: **46**
- Query metric rows: **522**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 3,233.261 | 3,233.261 | 3,233.261 |
| `semantic.update.module_bodies` | 1 | 1,719.206 | 1,719.206 | 1,719.206 |
| `universe_artifact.section_validation` | 1 | 1,260.033 | 1,260.033 | 1,260.033 |
| `archon.toolchain_load.universe` | 1 | 2,000.943 | 556.702 | 2,000.943 |
| `semantic.update.callable_bodies.initial` | 1 | 431.679 | 431.679 | 431.679 |
| `semantic.update.conformances` | 1 | 386.498 | 386.498 | 386.498 |
| `semantic.update.static_definitions` | 1 | 198.107 | 198.107 | 198.107 |
| `universe_artifact.relocation` | 1 | 126.253 | 126.253 | 126.253 |
| `semantic.update.source_index` | 1 | 92.346 | 92.346 | 92.346 |
| `semantic.update.callable_signatures` | 1 | 71.068 | 71.068 | 71.068 |
| `archon.command` | 1 | 8,467.419 | 66.915 | 8,467.419 |
| `archon.toolchain_load.universe_digest` | 1 | 57.382 | 57.382 | 57.382 |
| `universe_artifact.container_validation` | 1 | 51.139 | 51.139 | 51.139 |
| `package.check` | 1 | 6,341.608 | 40.116 | 6,341.608 |
| `semantic.update.declaration_surfaces` | 1 | 37.991 | 37.991 | 37.991 |
| `semantic.update.snapshot_publication` | 1 | 21.153 | 21.153 | 21.153 |
| `semantic.session_init` | 1 | 18.445 | 18.445 | 18.445 |
| `package.capture.total` | 1 | 6,287.422 | 16.953 | 6,287.422 |
| `package.dependency_admission` | 1 | 14.068 | 14.068 | 14.068 |
| `package.executable_finalize` | 1 | 12.774 | 12.774 | 12.774 |
| `semantic.update.formal_projection` | 1 | 10.602 | 10.602 | 10.602 |
| `package.query_freeze` | 1 | 7.933 | 7.933 | 7.933 |
| `universe_artifact.file_read` | 1 | 6.814 | 6.814 | 6.814 |
| `source_discovery` | 1 | 6.235 | 6.235 | 6.235 |
| `semantic.update.total` | 1 | 2,984.864 | 5.625 | 2,984.864 |
| `semantic.update.dependency_graphs` | 1 | 3.741 | 3.741 | 3.741 |
| `semantic.update.declarations` | 1 | 2.470 | 2.470 | 2.470 |
| `package.dependency_fingerprints` | 1 | 2.418 | 2.418 | 2.418 |
| `semantic.update.structural_shards` | 1 | 2.096 | 2.096 | 2.096 |
| `package.documentation` | 1 | 1.608 | 1.608 | 1.608 |
| `compilation` | 1 | 3,000.567 | 1.523 | 3,000.567 |
| `link` | 1 | 1.405 | 1.405 | 1.405 |
| `semantic.update.generic_headers` | 1 | 1.098 | 1.098 | 1.098 |
| `semantic.update.effects` | 1 | 0.794 | 0.794 | 0.794 |
| `archon.project_discovery` | 2 | 0.301 | 0.301 | 0.227 |
| `semantic.update.inputs` | 1 | 0.294 | 0.294 | 0.294 |
| `archon.dependency_resolution` | 1 | 0.143 | 0.143 | 0.143 |
| `archon.toolchain_load.total` | 1 | 2,058.435 | 0.079 | 2,058.435 |
| `semantic.update.advisory` | 1 | 0.066 | 0.066 | 0.066 |
| `archon.toolchain_load.definition` | 1 | 0.032 | 0.032 | 0.032 |
| `semantic.update.invalidation` | 1 | 0.029 | 0.029 | 0.029 |
| `archon.root_action` | 1 | 6,341.626 | 0.018 | 6,341.626 |
| `package.incremental_graph` | 1 | 3,233.262 | 0.002 | 3,233.262 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.000 | 0.000 | 0.000 |

## Recorder coverage

- Root-span union: **8,467.419 ms**
- Recorder time outside root spans: **0.014 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 326 | 4 | 0 | 609 | 320 | 192.793 | 2.636 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 26.364 | 1.045 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 22.613 | 0.547 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 7.780 | 2.617 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 5.981 | 5.981 |
| `source_formal_attachment` | 326 | 0 | 0 | 326 | 0 | 2.617 | 0.063 |
| `callable_definition` | 636 | 320 | 0 | 316 | 0 | 2.405 | 0.030 |
| `linked_name` | 186 | 0 | 0 | 186 | 0 | 2.139 | 0.036 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.856 | 0.126 |
| `module_behavior_route` | 146 | 0 | 0 | 146 | 0 | 1.173 | 0.032 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.089 | 0.076 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.043 | 0.130 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.884 | 0.180 |
| `module_static_bindings` | 148 | 100 | 0 | 48 | 11 | 0.557 | 0.032 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.539 | 0.058 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.354 | 0.012 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.311 | 0.015 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.268 | 0.009 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.251 | 0.022 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.249 | 0.009 |
| `source_structure` | 37 | 0 | 0 | 37 | 0 | 0.224 | 0.020 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.162 | 0.026 |
| `linked_interface` | 432 | 395 | 0 | 37 | 0 | 0.147 | 0.011 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.141 | 0.011 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.104 | 0.104 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.045 | 0.006 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.008 | 0.008 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 47.929 | 1.108 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 40.933 | 2.636 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 28.692 | 2.039 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 17.757 | 0.317 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 18 | 36 | 11.372 | 2.074 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 15 | 28 | 10.963 | 1.352 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 16 | 31 | 9.349 | 1.565 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 29 | 9.213 | 1.407 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 7.111 | 1.045 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 18 | 30 | 6.897 | 0.593 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 10 | 19 | 6.643 | 0.960 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 7 | 13 | 6.441 | 1.510 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 6.259 | 0.495 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 5.981 | 5.981 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 4.956 | 2.617 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.842 | 1.706 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 4.721 | 0.550 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.430 | 0.906 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 7 | 11 | 4.387 | 0.863 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.561 | 0.547 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.approximate }` | `` | 3 | 6 | 3.463 | 1.300 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 2.844 | 0.632 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.prefix }` | `` | 2 | 4 | 1.668 | 0.889 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.042 | 0.076 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 248 | 123 | 0.982 | 0.030 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.894 | 0.230 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.872 | 0.027 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 124 | 124 | 0.872 | 0.012 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.586 | 0.018 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.574 | 0.121 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 49 | 49 | 0.561 | 0.021 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 53 | 53 | 0.439 | 0.013 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 109 | 54 | 0.397 | 0.019 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 48 | 48 | 0.369 | 0.014 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.364 | 0.039 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.348 | 0.036 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.338 | 0.125 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.338 | 0.053 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.314 | 0.018 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.302 | 0.036 |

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
| `incremental_graph.dependency_conversion_ns` | 1,866 | 1,244.122 | 666.732 | 7.067 |
| `incremental_graph.node_capture_ns` | 1,866 | 3,208.311 | 1,719.352 | 8.151 |
| `incremental_graph.stable_query_key_ns` | 1,871 | 1,969.252 | 1,052.513 | 2.000 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,306 | 1,418 | 1.086 | 2 |
| `generic_inference_constraints_per_solve` | 305 | 523 | 1.715 | 5 |
| `incremental_graph.dependencies_per_node` | 1,866 | 1,171 | 0.628 | 6 |
