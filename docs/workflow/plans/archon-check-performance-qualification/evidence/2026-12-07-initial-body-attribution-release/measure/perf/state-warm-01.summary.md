# Archon performance report summary

- Run: `archon.check.measure.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `0fb5d3f94e6b8893c5060e3d05cc7f8c5f536072`
- Recorder elapsed: **3,670.130 ms**
- Spans: **1646**
- Query metric rows: **448**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `universe_artifact.section_validation` | 1 | 1,208.566 | 1,208.566 | 1,208.566 |
| `archon.toolchain_load.universe` | 1 | 1,997.455 | 596.845 | 1,997.455 |
| `semantic.update.conformances` | 1 | 398.550 | 398.550 | 398.550 |
| `semantic.update.callable_bodies.downstream` | 1 | 220.152 | 220.152 | 220.152 |
| `semantic.update.static_definitions` | 1 | 217.247 | 217.247 | 217.247 |
| `semantic.update.callable_bodies.initial.convergence` | 1 | 201.847 | 201.847 | 201.847 |
| `semantic.callable_signature_snapshot` | 73 | 186.591 | 186.591 | 3.837 |
| `callable_body.recompute_lifecycle` | 358 | 176.533 | 176.533 | 2.500 |
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 170.873 | 170.873 | 170.873 |
| `universe_artifact.relocation` | 1 | 135.639 | 135.639 | 135.639 |
| `semantic.update.callable_signatures` | 1 | 73.041 | 73.041 | 73.041 |
| `archon.command` | 1 | 3,670.032 | 58.638 | 3,670.032 |
| `archon.toolchain_load.universe_digest` | 1 | 54.849 | 54.849 | 54.849 |
| `universe_artifact.container_validation` | 1 | 49.629 | 49.629 | 49.629 |
| `package.capture.total` | 1 | 1,541.913 | 49.010 | 1,541.913 |
| `semantic.update.declaration_surfaces` | 1 | 39.879 | 39.879 | 39.879 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 38.189 | 38.189 | 38.189 |
| `semantic.update.snapshot_publication` | 1 | 20.540 | 20.540 | 20.540 |
| `semantic.update.module_initializers` | 1 | 20.415 | 20.415 | 20.415 |
| `semantic.session_init` | 1 | 19.821 | 19.821 | 19.821 |
| `package.executable_finalize` | 1 | 15.627 | 15.627 | 15.627 |
| `package.dependency_admission` | 1 | 13.979 | 13.979 | 13.979 |
| `semantic.update.callable_bodies.initial.main` | 1 | 13.466 | 13.466 | 13.466 |
| `callable_body.preparation` | 362 | 12.349 | 12.349 | 0.353 |
| `package.query_freeze` | 1 | 8.221 | 8.221 | 8.221 |
| `universe_artifact.file_read` | 1 | 6.777 | 6.777 | 6.777 |
| `source_discovery` | 1 | 6.527 | 6.527 | 6.527 |
| `semantic.update.total` | 1 | 1,437.082 | 6.420 | 1,437.082 |
| `semantic.update.dependency_graphs` | 1 | 4.173 | 4.173 | 4.173 |
| `callable_body.reuse_validation` | 75 | 3.410 | 3.410 | 0.148 |
| `package.check` | 1 | 1,558.551 | 2.657 | 1,558.551 |
| `semantic.update.declarations` | 1 | 2.642 | 2.642 | 2.642 |
| `callable_body.fingerprint` | 362 | 2.559 | 2.559 | 0.021 |
| `package.dependency_fingerprints` | 1 | 2.461 | 2.461 | 2.461 |
| `semantic.update.structural_shards` | 1 | 2.253 | 2.253 | 2.253 |
| `semantic.update.diagnostics` | 1 | 1.837 | 1.837 | 1.837 |
| `link` | 1 | 1.587 | 1.587 | 1.587 |
| `compilation` | 1 | 1,455.872 | 1.576 | 1,455.872 |
| `semantic.update.generic_headers` | 1 | 1.133 | 1.133 | 1.133 |
| `semantic.update.module_publication_prep` | 1 | 1.049 | 1.049 | 1.049 |
| `semantic.update.effects` | 1 | 1.049 | 1.049 | 1.049 |
| `semantic.update.module_bindings` | 1 | 0.882 | 0.882 | 0.882 |
| `semantic.update.formal_projection` | 1 | 0.707 | 0.707 | 0.707 |
| `semantic.update.source_index` | 1 | 0.373 | 0.373 | 0.373 |
| `semantic.update.inputs` | 1 | 0.301 | 0.301 | 0.301 |
| `archon.project_discovery` | 2 | 0.281 | 0.281 | 0.213 |
| `callable_body.declaration_contract` | 364 | 0.230 | 0.230 | 0.013 |
| `archon.dependency_resolution` | 1 | 0.137 | 0.137 | 0.137 |
| `archon.toolchain_load.total` | 1 | 2,052.411 | 0.074 | 2,052.411 |
| `archon.toolchain_load.definition` | 1 | 0.032 | 0.032 | 0.032 |
| `semantic.update.advisory` | 1 | 0.029 | 0.029 | 0.029 |
| `semantic.update.invalidation` | 1 | 0.026 | 0.026 | 0.026 |
| `archon.root_action` | 1 | 1,558.566 | 0.015 | 1,558.566 |
| `semantic.update.callable_bodies.initial` | 1 | 424.381 | 0.007 | 424.381 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `semantic.update.module_bodies` | 1 | 244.339 | 0.002 | 244.339 |
| `universe_artifact.publication` | 1 | 0.000 | 0.000 | 0.000 |

## Recorder coverage

- Root-span union: **3,670.032 ms**
- Recorder time outside root spans: **0.098 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 75 | 4 | 0 | 358 | 69 | 48.823 | 2.329 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 35.436 | 3.118 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 22.790 | 0.514 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 8.458 | 2.901 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 5.043 | 5.043 |
| `module_behavior_route` | 138 | 0 | 0 | 138 | 0 | 2.596 | 1.321 |
| `callable_definition` | 385 | 69 | 0 | 316 | 0 | 2.544 | 0.045 |
| `linked_name` | 178 | 0 | 0 | 178 | 0 | 2.198 | 0.047 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.759 | 0.037 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.432 | 0.147 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.224 | 0.147 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.884 | 0.178 |
| `module_static_bindings` | 185 | 123 | 0 | 62 | 25 | 0.857 | 0.104 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.531 | 0.078 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.414 | 0.045 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.329 | 0.020 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.297 | 0.014 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.248 | 0.008 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.248 | 0.021 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.167 | 0.020 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.156 | 0.012 |
| `linked_interface` | 424 | 387 | 0 | 37 | 0 | 0.141 | 0.008 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.121 | 0.121 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.054 | 0.010 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.008 | 0.008 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.008 | 0.008 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 38 | 159 | 19.895 | 1.038 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 17.963 | 0.307 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 13 | 29 | 13.100 | 2.040 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 9.870 | 3.118 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 8.337 | 2.032 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 7.142 | 0.491 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 6.069 | 0.643 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 5.613 | 2.901 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 5.043 | 5.043 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.478 | 1.444 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 3 | 55 | 3.723 | 2.329 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.523 | 0.514 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 3.226 | 0.836 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 2 | 15 | 1.897 | 0.984 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 3 | 7 | 1.769 | 0.743 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 6 | 18 | 1.660 | 0.334 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 8 | 8 | 1.425 | 1.321 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.375 | 0.147 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 161 | 123 | 1.141 | 0.045 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 1 | 10 | 0.928 | 0.928 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.860 | 0.053 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.671 | 0.155 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.643 | 0.037 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 1 | 7 | 0.626 | 0.626 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.596 | 0.151 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.487 | 0.029 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 1 | 16 | 0.398 | 0.398 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 57 | 54 | 0.392 | 0.016 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.360 | 0.034 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.354 | 0.029 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 1 | 15 | 0.352 | 0.352 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.338 | 0.117 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.326 | 0.042 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 40 | 40 | 0.323 | 0.015 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.284 | 0.013 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.283 | 0.030 |
| `constructor_initialization` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.270 | 0.045 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.258 | 0.014 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 4 | 2 | 0.257 | 0.140 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 49 | 18 | 0.254 | 0.056 |

## Counters

| Counter | Value |
|---|---:|
| `callable_signature_snapshot_entries` | 240,608 |
| `type_store_intern_requests` | 43,556 |
| `type_store_intern_hits` | 39,925 |
| `conformance_contributions_examined` | 22,619 |
| `type_normalization_calls` | 14,155 |
| `conformance_bucket_reads` | 8,380 |
| `semantic_db_undo_dependency_entries` | 4,237 |
| `type_relation_memo_misses` | 4,067 |
| `type_relation_pairs_evaluated` | 4,067 |
| `type_relation_steps` | 4,067 |
| `type_store_intern_misses` | 3,631 |
| `canonical_query.immutable_hits` | 3,303 |
| `canonical_query.total_rows_examined` | 2,636 |
| `semantic_db_undo_dependency_forward_entries` | 2,636 |
| `semantic_db_undo_product_entries` | 2,636 |
| `semantic_db_undo_query_state_entries` | 2,636 |
| `semantic_db_undo_last_known_good_entries` | 2,599 |
| `type_relation_subtype_checks` | 2,597 |
| `type_substitution_nodes_visited` | 2,136 |
| `semantic_db_undo_dependency_reverse_entries` | 1,601 |
| `canonical_query.ready_eligible` | 1,481 |
| `relation_hit_assumption_hashes` | 1,313 |
| `trait_surfaces_examined` | 1,262 |
| `generic_conformance_proof_attempts` | 1,162 |
| `generic_conformance_proof_queries` | 1,030 |
| `canonical_query.rejected` | 976 |
| `canonical_query_rejected_unsupported_query_kind` | 513 |
| `flow_bindings_visited` | 497 |
| `generic_inference_constraints_visited` | 491 |
| `canonical_query_rejected_negative_local_candidate_set` | 448 |
| `callable_body_declaration_contract_currentness_checks` | 362 |
| `callable_body_declaration_contract_observations` | 362 |
| `callable_body_fingerprint_initial_calls` | 362 |
| `callable_body_requests` | 362 |
| `callable_body_recomputed` | 358 |
| `generic_inference_constraints_generated` | 299 |
| `generic_inference_solve_calls` | 271 |
| `generic_inference_constraints_requeued` | 192 |
| `generic_inference_sessions` | 181 |
| `semantic_reverse_closure_nodes_visited` | 166 |
| `semantic_reverse_closure_seeds` | 158 |
| `flow_states_joined` | 152 |
| `flow_facts_visited` | 130 |
| `type_relation_assignability_checks` | 127 |
| `generic_conformance_derived_proofs` | 112 |
| `flow_fixpoint_entries_visited` | 105 |
| `type_substitution_nodes_rebuilt` | 79 |
| `flow_join_calls` | 76 |
| `callable_signature_snapshots` | 73 |
| `semantic_db_undo_module_key_entries` | 44 |
| `semantic_callable_body_module_pass_queries` | 38 |
| `semantic_callable_body_downstream_pass_queries` | 31 |
| `flow_fixpoint_key_builds` | 26 |
| `flow_widen_bindings_visited` | 24 |
| `semantic_reverse_closure_edges_considered` | 18 |
| `canonical_query_rejected_mutable_dependency` | 9 |
| `flow_loop_probes` | 7 |
| `canonical_query_rejected_final_aggregate_mismatch` | 6 |
| `flow_widen_calls` | 6 |
| `callable_body_direct_reuse` | 4 |
| `callable_body_declaration_contract_acquisitions` | 2 |
| `type_substitution_summary_computations` | 2 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,162 | 1,274 | 1.096 | 2 |
| `generic_inference_constraints_per_solve` | 271 | 422 | 1.557 | 5 |

