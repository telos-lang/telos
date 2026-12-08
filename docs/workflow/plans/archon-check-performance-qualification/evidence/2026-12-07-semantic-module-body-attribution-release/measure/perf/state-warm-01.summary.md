# Archon performance report summary

- Run: `archon.check.measure.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `7c6897a4d76fb8c6d765ec2818030253e88fd699`
- Recorder elapsed: **8,684.345 ms**
- Spans: **51**
- Query metric rows: **522**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 1 | 3,227.963 | 3,227.963 | 3,227.963 |
| `semantic.update.callable_bodies.downstream` | 1 | 1,878.926 | 1,878.926 | 1,878.926 |
| `universe_artifact.section_validation` | 1 | 1,233.407 | 1,233.407 | 1,233.407 |
| `archon.toolchain_load.universe` | 1 | 1,993.054 | 578.540 | 1,993.054 |
| `semantic.update.callable_bodies.initial` | 1 | 471.122 | 471.122 | 471.122 |
| `semantic.update.conformances` | 1 | 392.397 | 392.397 | 392.397 |
| `semantic.update.static_definitions` | 1 | 201.929 | 201.929 | 201.929 |
| `universe_artifact.relocation` | 1 | 125.052 | 125.052 | 125.052 |
| `semantic.update.source_index` | 1 | 97.400 | 97.400 | 97.400 |
| `semantic.update.callable_signatures` | 1 | 75.135 | 75.135 | 75.135 |
| `archon.toolchain_load.universe_digest` | 1 | 55.846 | 55.846 | 55.846 |
| `archon.command` | 1 | 8,684.338 | 53.420 | 8,684.338 |
| `universe_artifact.container_validation` | 1 | 49.246 | 49.246 | 49.246 |
| `semantic.update.declaration_surfaces` | 1 | 38.706 | 38.706 | 38.706 |
| `package.check` | 1 | 6,581.501 | 38.623 | 6,581.501 |
| `semantic.update.module_initializers` | 1 | 21.646 | 21.646 | 21.646 |
| `semantic.update.snapshot_publication` | 1 | 21.118 | 21.118 | 21.118 |
| `semantic.session_init` | 1 | 19.936 | 19.936 | 19.936 |
| `package.capture.total` | 1 | 6,528.797 | 17.640 | 6,528.797 |
| `package.dependency_admission` | 1 | 14.081 | 14.081 | 14.081 |
| `package.executable_finalize` | 1 | 12.872 | 12.872 | 12.872 |
| `semantic.update.formal_projection` | 1 | 10.958 | 10.958 | 10.958 |
| `package.query_freeze` | 1 | 7.515 | 7.515 | 7.515 |
| `universe_artifact.file_read` | 1 | 6.804 | 6.804 | 6.804 |
| `source_discovery` | 1 | 5.671 | 5.671 | 5.671 |
| `semantic.update.total` | 1 | 3,230.611 | 5.559 | 3,230.611 |
| `semantic.update.dependency_graphs` | 1 | 3.696 | 3.696 | 3.696 |
| `semantic.update.declarations` | 1 | 2.474 | 2.474 | 2.474 |
| `semantic.update.diagnostics` | 1 | 2.229 | 2.229 | 2.229 |
| `package.dependency_fingerprints` | 1 | 2.138 | 2.138 | 2.138 |
| `semantic.update.structural_shards` | 1 | 2.093 | 2.093 | 2.093 |
| `compilation` | 1 | 3,246.414 | 1.551 | 3,246.414 |
| `package.documentation` | 1 | 1.518 | 1.518 | 1.518 |
| `semantic.update.generic_headers` | 1 | 1.441 | 1.441 | 1.441 |
| `link` | 1 | 1.380 | 1.380 | 1.380 |
| `semantic.update.effects` | 1 | 1.265 | 1.265 | 1.265 |
| `semantic.update.module_publication_prep` | 1 | 1.241 | 1.241 | 1.241 |
| `semantic.update.module_bindings` | 1 | 0.895 | 0.895 | 0.895 |
| `semantic.update.inputs` | 1 | 0.289 | 0.289 | 0.289 |
| `archon.project_discovery` | 2 | 0.264 | 0.264 | 0.200 |
| `archon.dependency_resolution` | 1 | 0.133 | 0.133 | 0.133 |
| `archon.toolchain_load.total` | 1 | 2,049.005 | 0.082 | 2,049.005 |
| `semantic.update.advisory` | 1 | 0.060 | 0.060 | 0.060 |
| `semantic.update.invalidation` | 1 | 0.030 | 0.030 | 0.030 |
| `archon.toolchain_load.definition` | 1 | 0.023 | 0.023 | 0.023 |
| `archon.root_action` | 1 | 6,581.517 | 0.016 | 6,581.517 |
| `universe_artifact.publication` | 1 | 0.005 | 0.005 | 0.005 |
| `semantic.update.module_bodies` | 1 | 1,904.940 | 0.002 | 1,904.940 |
| `package.incremental_graph` | 1 | 3,227.964 | 0.001 | 3,227.964 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **8,684.338 ms**
- Recorder time outside root spans: **0.007 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 326 | 4 | 0 | 609 | 320 | 212.138 | 3.131 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 27.225 | 1.140 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 22.629 | 0.591 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 7.553 | 2.564 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 5.525 | 5.525 |
| `source_formal_attachment` | 326 | 0 | 0 | 326 | 0 | 4.586 | 1.429 |
| `linked_name` | 186 | 0 | 0 | 186 | 0 | 2.400 | 0.038 |
| `callable_definition` | 636 | 320 | 0 | 316 | 0 | 2.291 | 0.041 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.648 | 0.032 |
| `module_behavior_route` | 146 | 0 | 0 | 146 | 0 | 1.275 | 0.040 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.239 | 0.130 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 1.029 | 0.487 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.017 | 0.129 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.850 | 0.177 |
| `module_static_bindings` | 148 | 100 | 0 | 48 | 11 | 0.626 | 0.046 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.474 | 0.018 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.333 | 0.025 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.328 | 0.026 |
| `source_structure` | 37 | 0 | 0 | 37 | 0 | 0.266 | 0.024 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.252 | 0.009 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.242 | 0.020 |
| `linked_interface` | 432 | 395 | 0 | 37 | 0 | 0.144 | 0.008 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.137 | 0.008 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.134 | 0.028 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.112 | 0.112 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.060 | 0.013 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.011 | 0.011 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.006 | 0.006 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 125 | 246 | 53.130 | 1.498 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 55 | 107 | 45.445 | 3.131 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 29 | 45 | 31.135 | 2.566 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 17.912 | 0.397 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 18 | 36 | 12.340 | 2.372 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 15 | 28 | 11.847 | 1.461 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 29 | 11.548 | 2.752 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 16 | 31 | 9.971 | 1.453 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 7.705 | 1.140 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 10 | 19 | 7.652 | 1.411 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 7 | 13 | 7.326 | 1.578 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 18 | 30 | 7.129 | 0.746 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 5.894 | 0.426 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 5.525 | 5.525 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 5.308 | 0.857 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.944 | 1.530 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 4.851 | 2.564 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 7 | 11 | 4.682 | 0.847 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.602 | 0.935 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.470 | 0.591 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.approximate }` | `` | 3 | 6 | 3.143 | 1.288 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 2.883 | 0.573 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.prefix }` | `` | 2 | 4 | 1.844 | 0.971 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 15 | 15 | 1.788 | 1.429 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.176 | 0.130 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 248 | 123 | 0.992 | 0.041 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 124 | 124 | 0.934 | 0.023 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.796 | 0.035 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.783 | 0.487 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.700 | 0.172 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.624 | 0.025 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 49 | 49 | 0.618 | 0.035 |
| `source_formal_attachment` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 53 | 53 | 0.601 | 0.057 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.557 | 0.118 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.434 | 0.038 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 48 | 48 | 0.405 | 0.026 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 109 | 54 | 0.387 | 0.030 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.358 | 0.051 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.330 | 0.117 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.306 | 0.022 |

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
| `incremental_graph.dependency_conversion_ns` | 1,866 | 1,236.972 | 662.900 | 6.461 |
| `incremental_graph.node_capture_ns` | 1,866 | 3,203.542 | 1,716.796 | 7.477 |
| `incremental_graph.stable_query_key_ns` | 1,871 | 1,971.381 | 1,053.651 | 3.602 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,306 | 1,418 | 1.086 | 2 |
| `generic_inference_constraints_per_solve` | 305 | 523 | 1.715 | 5 |
| `incremental_graph.dependencies_per_node` | 1,866 | 1,171 | 0.628 | 6 |
