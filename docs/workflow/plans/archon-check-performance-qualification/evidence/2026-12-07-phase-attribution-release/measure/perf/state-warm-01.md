# Archon performance report summary

- Run: `archon.check.measure.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **8,563.432 ms**
- Spans: **24**
- Query metric rows: **522**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `package.incremental_graph` | 1 | 3,215.011 | 3,215.011 | 3,215.011 |
| `compilation` | 1 | 3,133.154 | 3,133.154 | 3,133.154 |
| `universe_artifact.section_validation` | 1 | 1,229.020 | 1,229.020 | 1,229.020 |
| `archon.toolchain_load.universe` | 1 | 1,992.475 | 566.310 | 1,992.475 |
| `universe_artifact.relocation` | 1 | 128.883 | 128.883 | 128.883 |
| `universe_artifact.container_validation` | 1 | 58.906 | 58.906 | 58.906 |
| `archon.command` | 1 | 8,563.418 | 58.619 | 8,563.418 |
| `archon.toolchain_load.universe_digest` | 1 | 57.057 | 57.057 | 57.057 |
| `package.capture.total` | 1 | 6,403.872 | 37.529 | 6,403.872 |
| `package.check` | 1 | 6,454.611 | 36.054 | 6,454.611 |
| `package.dependency_admission` | 1 | 14.684 | 14.684 | 14.684 |
| `universe_artifact.file_read` | 1 | 9.356 | 9.356 | 9.356 |
| `package.query_freeze` | 1 | 7.614 | 7.614 | 7.614 |
| `source_discovery` | 1 | 6.858 | 6.858 | 6.858 |
| `package.dependency_fingerprints` | 1 | 2.232 | 2.232 | 2.232 |
| `package.documentation` | 1 | 1.474 | 1.474 | 1.474 |
| `archon.project_discovery` | 2 | 0.283 | 0.283 | 0.215 |
| `archon.dependency_resolution` | 1 | 0.245 | 0.245 | 0.245 |
| `archon.toolchain_load.total` | 1 | 2,049.644 | 0.076 | 2,049.644 |
| `archon.toolchain_load.definition` | 1 | 0.036 | 0.036 | 0.036 |
| `archon.root_action` | 1 | 6,454.627 | 0.016 | 6,454.627 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **8,563.418 ms**
- Recorder time outside root spans: **0.014 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 326 | 4 | 0 | 609 | 320 | 206.755 | 2.638 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 26.871 | 1.035 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 23.413 | 0.623 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 7.764 | 2.682 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 5.508 | 5.508 |
| `source_formal_attachment` | 326 | 0 | 0 | 326 | 0 | 2.979 | 0.073 |
| `linked_name` | 186 | 0 | 0 | 186 | 0 | 2.360 | 0.037 |
| `callable_definition` | 636 | 320 | 0 | 316 | 0 | 2.347 | 0.033 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.705 | 0.036 |
| `module_behavior_route` | 146 | 0 | 0 | 146 | 0 | 1.260 | 0.026 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.185 | 0.080 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.121 | 0.136 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.865 | 0.178 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.597 | 0.078 |
| `module_static_bindings` | 148 | 100 | 0 | 48 | 11 | 0.574 | 0.033 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.336 | 0.015 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.329 | 0.010 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.266 | 0.022 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.266 | 0.010 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.250 | 0.011 |
| `source_structure` | 37 | 0 | 0 | 37 | 0 | 0.226 | 0.018 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.151 | 0.013 |
| `linked_interface` | 432 | 395 | 0 | 37 | 0 | 0.145 | 0.009 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.119 | 0.019 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.099 | 0.099 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.053 | 0.013 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.008 | 0.008 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.008 | 0.008 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 50.032 | 1.124 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 46.060 | 2.638 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 29.608 | 2.172 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 18.466 | 0.394 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 15 | 28 | 13.668 | 2.096 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 18 | 36 | 13.366 | 2.525 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 29 | 10.141 | 1.606 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 16 | 31 | 9.524 | 1.419 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 7.232 | 1.035 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 18 | 30 | 7.137 | 0.676 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 10 | 19 | 7.071 | 1.011 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 7 | 13 | 6.403 | 1.553 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 5.975 | 0.447 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 5.508 | 5.508 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 5.287 | 0.597 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 5.001 | 2.682 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.849 | 1.640 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 7 | 11 | 4.374 | 1.053 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.261 | 0.957 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.611 | 0.623 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 3.153 | 0.771 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.approximate }` | `` | 3 | 6 | 2.860 | 1.241 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.prefix }` | `` | 2 | 4 | 1.662 | 0.867 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.140 | 0.080 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 124 | 124 | 1.050 | 0.073 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 248 | 123 | 0.942 | 0.033 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.850 | 0.031 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.825 | 0.166 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 49 | 49 | 0.680 | 0.032 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.599 | 0.016 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 53 | 53 | 0.588 | 0.023 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.574 | 0.123 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 48 | 48 | 0.455 | 0.025 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 109 | 54 | 0.390 | 0.022 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.362 | 0.138 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.354 | 0.033 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.345 | 0.031 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.326 | 0.027 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.311 | 0.024 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.301 | 0.027 |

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
