# Archon performance report summary

- Run: `archon.check.measure.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **8,182.293 ms**
- Spans: **24**
- Query metric rows: **522**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `package.incremental_graph` | 1 | 3,122.143 | 3,122.143 | 3,122.143 |
| `compilation` | 1 | 2,832.235 | 2,832.235 | 2,832.235 |
| `universe_artifact.section_validation` | 1 | 1,183.286 | 1,183.286 | 1,183.286 |
| `archon.toolchain_load.universe` | 1 | 1,947.167 | 582.792 | 1,947.167 |
| `universe_artifact.relocation` | 1 | 124.491 | 124.491 | 124.491 |
| `archon.command` | 1 | 8,182.285 | 104.983 | 8,182.285 |
| `archon.toolchain_load.universe_digest` | 1 | 57.587 | 57.587 | 57.587 |
| `universe_artifact.container_validation` | 1 | 49.259 | 49.259 | 49.259 |
| `package.check` | 1 | 6,071.767 | 44.245 | 6,071.767 |
| `package.capture.total` | 1 | 6,014.198 | 40.171 | 6,014.198 |
| `package.dependency_admission` | 1 | 13.322 | 13.322 | 13.322 |
| `source_discovery` | 1 | 8.583 | 8.583 | 8.583 |
| `package.query_freeze` | 1 | 7.345 | 7.345 | 7.345 |
| `universe_artifact.file_read` | 1 | 7.339 | 7.339 | 7.339 |
| `package.dependency_fingerprints` | 1 | 2.002 | 2.002 | 2.002 |
| `package.documentation` | 1 | 1.718 | 1.718 | 1.718 |
| `archon.project_discovery` | 2 | 0.435 | 0.435 | 0.366 |
| `archon.dependency_resolution` | 1 | 0.139 | 0.139 | 0.139 |
| `archon.toolchain_load.definition` | 1 | 0.109 | 0.109 | 0.109 |
| `archon.toolchain_load.total` | 1 | 2,004.946 | 0.083 | 2,004.946 |
| `archon.root_action` | 1 | 6,071.783 | 0.016 | 6,071.783 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **8,182.285 ms**
- Recorder time outside root spans: **0.008 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 326 | 4 | 0 | 609 | 320 | 180.321 | 2.608 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 25.480 | 0.991 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 22.482 | 0.495 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 7.295 | 2.475 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 4.865 | 4.865 |
| `source_formal_attachment` | 326 | 0 | 0 | 326 | 0 | 2.582 | 0.021 |
| `linked_name` | 186 | 0 | 0 | 186 | 0 | 2.016 | 0.036 |
| `callable_definition` | 636 | 320 | 0 | 316 | 0 | 1.972 | 0.026 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.564 | 0.019 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.100 | 0.067 |
| `module_behavior_route` | 146 | 0 | 0 | 146 | 0 | 1.097 | 0.022 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.041 | 0.132 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.803 | 0.177 |
| `module_static_bindings` | 148 | 100 | 0 | 48 | 11 | 0.532 | 0.031 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.497 | 0.078 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.339 | 0.010 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.319 | 0.011 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.261 | 0.009 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.255 | 0.012 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.240 | 0.021 |
| `source_structure` | 37 | 0 | 0 | 37 | 0 | 0.201 | 0.014 |
| `linked_interface` | 432 | 395 | 0 | 37 | 0 | 0.137 | 0.009 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.135 | 0.008 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.103 | 0.013 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.096 | 0.096 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.045 | 0.006 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.008 | 0.008 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.006 | 0.006 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 42.907 | 0.922 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 39.812 | 2.608 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 27.659 | 1.993 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 17.872 | 0.415 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 18 | 36 | 11.439 | 2.067 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 15 | 28 | 10.263 | 1.312 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 29 | 8.721 | 1.431 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 16 | 31 | 7.995 | 1.397 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 7.017 | 0.991 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 10 | 19 | 6.410 | 0.923 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 18 | 30 | 6.366 | 0.601 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 5.823 | 0.442 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 7 | 13 | 5.739 | 1.437 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 4.865 | 4.865 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 4.727 | 2.475 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 4.671 | 0.536 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.584 | 1.634 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.311 | 0.895 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 7 | 11 | 4.151 | 0.810 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.331 | 0.495 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.approximate }` | `` | 3 | 6 | 2.832 | 1.220 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 2.826 | 0.603 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.prefix }` | `` | 2 | 4 | 1.443 | 0.765 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.058 | 0.067 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 124 | 124 | 0.915 | 0.014 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.799 | 0.046 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 248 | 123 | 0.768 | 0.026 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.731 | 0.165 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.586 | 0.019 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.565 | 0.127 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 49 | 49 | 0.509 | 0.017 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 53 | 53 | 0.454 | 0.021 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.364 | 0.036 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.347 | 0.126 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 48 | 48 | 0.345 | 0.013 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 109 | 54 | 0.341 | 0.012 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.310 | 0.025 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.299 | 0.022 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.271 | 0.016 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.268 | 0.024 |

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

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,306 | 1,418 | 1.086 | 2 |
| `generic_inference_constraints_per_solve` | 305 | 523 | 1.715 | 5 |
