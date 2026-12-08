# Archon performance report summary

- Run: `archon.check.measure.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **8,911.606 ms**
- Spans: **46**
- Query metric rows: **522**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 3,156.626 | 3,156.626 | 3,156.626 |
| `semantic.update.module_bodies` | 1 | 1,749.644 | 1,749.644 | 1,749.644 |
| `universe_artifact.section_validation` | 1 | 1,398.685 | 1,398.685 | 1,398.685 |
| `archon.toolchain_load.universe` | 1 | 2,377.067 | 779.122 | 2,377.067 |
| `semantic.update.callable_bodies.initial` | 1 | 489.007 | 489.007 | 489.007 |
| `semantic.update.conformances` | 1 | 417.974 | 417.974 | 417.974 |
| `semantic.update.static_definitions` | 1 | 184.842 | 184.842 | 184.842 |
| `universe_artifact.relocation` | 1 | 142.554 | 142.554 | 142.554 |
| `semantic.update.source_index` | 1 | 92.996 | 92.996 | 92.996 |
| `archon.command` | 1 | 8,911.597 | 91.261 | 8,911.597 |
| `semantic.update.callable_signatures` | 1 | 78.570 | 78.570 | 78.570 |
| `archon.toolchain_load.universe_digest` | 1 | 54.541 | 54.541 | 54.541 |
| `universe_artifact.container_validation` | 1 | 50.176 | 50.176 | 50.176 |
| `semantic.update.declaration_surfaces` | 1 | 44.323 | 44.323 | 44.323 |
| `package.check` | 1 | 6,388.163 | 38.224 | 6,388.163 |
| `semantic.update.snapshot_publication` | 1 | 21.532 | 21.532 | 21.532 |
| `semantic.session_init` | 1 | 21.402 | 21.402 | 21.402 |
| `package.capture.total` | 1 | 6,334.828 | 15.851 | 6,334.828 |
| `package.dependency_admission` | 1 | 15.111 | 15.111 | 15.111 |
| `package.executable_finalize` | 1 | 12.542 | 12.542 | 12.542 |
| `semantic.update.formal_projection` | 1 | 10.856 | 10.856 | 10.856 |
| `package.query_freeze` | 1 | 7.339 | 7.339 | 7.339 |
| `source_discovery` | 1 | 7.017 | 7.017 | 7.017 |
| `universe_artifact.file_read` | 1 | 6.529 | 6.529 | 6.529 |
| `semantic.update.total` | 1 | 3,107.141 | 5.425 | 3,107.141 |
| `semantic.update.dependency_graphs` | 1 | 4.350 | 4.350 | 4.350 |
| `semantic.update.declarations` | 1 | 2.937 | 2.937 | 2.937 |
| `package.dependency_fingerprints` | 1 | 2.451 | 2.451 | 2.451 |
| `semantic.update.structural_shards` | 1 | 2.216 | 2.216 | 2.216 |
| `package.documentation` | 1 | 1.551 | 1.551 | 1.551 |
| `compilation` | 1 | 3,122.589 | 1.535 | 3,122.589 |
| `link` | 1 | 1.371 | 1.371 | 1.371 |
| `semantic.update.generic_headers` | 1 | 1.252 | 1.252 | 1.252 |
| `semantic.update.effects` | 1 | 0.838 | 0.838 | 0.838 |
| `semantic.update.inputs` | 1 | 0.297 | 0.297 | 0.297 |
| `archon.project_discovery` | 2 | 0.267 | 0.267 | 0.189 |
| `archon.dependency_resolution` | 1 | 0.137 | 0.137 | 0.137 |
| `archon.toolchain_load.total` | 1 | 2,431.751 | 0.090 | 2,431.751 |
| `archon.toolchain_load.definition` | 1 | 0.053 | 0.053 | 0.053 |
| `semantic.update.advisory` | 1 | 0.052 | 0.052 | 0.052 |
| `semantic.update.invalidation` | 1 | 0.031 | 0.031 | 0.031 |
| `archon.root_action` | 1 | 6,388.181 | 0.018 | 6,388.181 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `package.incremental_graph` | 1 | 3,156.627 | 0.001 | 3,156.627 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **8,911.597 ms**
- Recorder time outside root spans: **0.009 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 326 | 4 | 0 | 609 | 320 | 203.415 | 3.084 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 25.095 | 0.960 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 24.801 | 0.809 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 8.481 | 2.919 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 4.641 | 4.641 |
| `source_formal_attachment` | 326 | 0 | 0 | 326 | 0 | 2.581 | 0.017 |
| `callable_definition` | 636 | 320 | 0 | 316 | 0 | 2.577 | 0.048 |
| `linked_name` | 186 | 0 | 0 | 186 | 0 | 2.394 | 0.040 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.813 | 0.081 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.409 | 0.325 |
| `module_behavior_route` | 146 | 0 | 0 | 146 | 0 | 1.281 | 0.047 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.116 | 0.103 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.917 | 0.186 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.614 | 0.067 |
| `module_static_bindings` | 148 | 100 | 0 | 48 | 11 | 0.609 | 0.043 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.361 | 0.011 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.336 | 0.013 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.306 | 0.015 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.258 | 0.010 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.253 | 0.021 |
| `source_structure` | 37 | 0 | 0 | 37 | 0 | 0.225 | 0.021 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.189 | 0.036 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.188 | 0.030 |
| `linked_interface` | 432 | 395 | 0 | 37 | 0 | 0.146 | 0.010 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.108 | 0.108 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.049 | 0.008 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.016 | 0.016 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.012 | 0.012 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.006 | 0.006 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 50.876 | 1.857 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 44.107 | 3.084 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 31.326 | 2.122 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 19.372 | 0.754 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 18 | 36 | 12.119 | 2.309 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 15 | 28 | 11.272 | 1.439 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 29 | 9.275 | 1.464 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 16 | 31 | 9.220 | 1.535 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 10 | 19 | 7.496 | 1.212 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 18 | 30 | 6.854 | 0.596 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 6.346 | 0.935 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 7 | 13 | 6.237 | 1.460 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 6.059 | 0.455 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 5.617 | 2.919 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 5.049 | 1.576 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 7 | 11 | 4.912 | 1.007 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 4.862 | 0.597 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 4.641 | 4.641 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.120 | 0.960 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.949 | 0.809 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.approximate }` | `` | 3 | 6 | 3.102 | 1.460 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 2.793 | 0.581 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.prefix }` | `` | 2 | 4 | 1.569 | 0.838 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 248 | 123 | 1.146 | 0.048 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.072 | 0.103 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 124 | 124 | 0.888 | 0.013 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.838 | 0.033 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.797 | 0.172 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 49 | 49 | 0.716 | 0.032 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.669 | 0.073 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.579 | 0.128 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.482 | 0.078 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 48 | 48 | 0.474 | 0.047 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 53 | 53 | 0.450 | 0.013 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.415 | 0.156 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 109 | 54 | 0.392 | 0.015 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.377 | 0.036 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.358 | 0.033 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 4 | 2 | 0.356 | 0.195 |
| `unlinked_interface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 1 | 1 | 0.325 | 0.325 |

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
| `incremental_graph.dependency_conversion_ns` | 1,866 | 1,209.352 | 648.099 | 6.093 |
| `incremental_graph.node_capture_ns` | 1,866 | 3,132.698 | 1,678.831 | 7.129 |
| `incremental_graph.stable_query_key_ns` | 1,871 | 1,927.616 | 1,030.260 | 2.028 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,306 | 1,418 | 1.086 | 2 |
| `generic_inference_constraints_per_solve` | 305 | 523 | 1.715 | 5 |
| `incremental_graph.dependencies_per_node` | 1,866 | 1,171 | 0.628 | 6 |
