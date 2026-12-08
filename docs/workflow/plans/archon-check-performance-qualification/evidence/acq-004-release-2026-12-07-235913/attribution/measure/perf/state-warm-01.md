# Archon performance report summary

- Run: `archon.check.measure.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `89fa9338f45d5be29527602568db8453853e3abb`
- Recorder elapsed: **3,279.151 ms**
- Spans: **3876**
- Query metric rows: **448**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `universe_artifact.section_validation` | 1 | 1,204.130 | 1,204.130 | 1,204.130 |
| `archon.toolchain_load.universe` | 1 | 1,973.566 | 551.828 | 1,973.566 |
| `semantic.update.conformances` | 1 | 401.568 | 401.568 | 401.568 |
| `semantic.update.static_definitions` | 1 | 197.332 | 197.332 | 197.332 |
| `universe_artifact.relocation` | 1 | 160.070 | 160.070 | 160.070 |
| `callable_body.checker` | 358 | 87.462 | 87.462 | 1.737 |
| `semantic.update.callable_signatures` | 1 | 74.142 | 74.142 | 74.142 |
| `callable_body.post_checker` | 358 | 72.372 | 72.372 | 0.847 |
| `archon.toolchain_load.universe_digest` | 1 | 54.494 | 54.494 | 54.494 |
| `archon.command` | 1 | 3,278.703 | 53.995 | 3,278.703 |
| `universe_artifact.container_validation` | 1 | 51.147 | 51.147 | 51.147 |
| `semantic.update.callable_bodies.downstream` | 1 | 48.904 | 48.904 | 48.904 |
| `semantic.body_session.witness_plans` | 2 | 43.902 | 43.902 | 32.574 |
| `package.capture.total` | 1 | 1,180.379 | 41.762 | 1,180.379 |
| `semantic.update.declaration_surfaces` | 1 | 38.821 | 38.821 | 38.821 |
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 167.758 | 30.222 | 167.758 |
| `semantic.update.module_initializers` | 1 | 21.162 | 21.162 | 21.162 |
| `semantic.session_init` | 1 | 18.661 | 18.661 | 18.661 |
| `semantic.update.snapshot_publication` | 1 | 18.329 | 18.329 | 18.329 |
| `semantic.update.callable_bodies.initial.main` | 1 | 16.571 | 16.571 | 16.571 |
| `package.dependency_admission` | 1 | 13.227 | 13.227 | 13.227 |
| `package.executable_finalize` | 1 | 12.789 | 12.789 | 12.789 |
| `semantic.body_session.effective_signature_publication` | 330 | 8.424 | 8.424 | 0.087 |
| `package.query_freeze` | 1 | 7.042 | 7.042 | 7.042 |
| `universe_artifact.file_read` | 1 | 6.390 | 6.390 | 6.390 |
| `semantic.update.total` | 1 | 1,088.584 | 6.271 | 1,088.584 |
| `source_discovery` | 1 | 6.200 | 6.200 | 6.200 |
| `callable_body.dependency_replay.session` | 73 | 4.727 | 4.727 | 0.218 |
| `callable_body.preparation` | 362 | 11.305 | 4.697 | 0.334 |
| `callable_body.dependency_replay.query` | 362 | 4.252 | 4.252 | 0.172 |
| `semantic.update.dependency_graphs` | 1 | 4.226 | 4.226 | 4.226 |
| `callable_body.reuse_validation` | 75 | 3.303 | 3.303 | 0.141 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 37.822 | 2.938 | 37.822 |
| `callable_body.wake_roots` | 9 | 2.823 | 2.823 | 1.792 |
| `semantic.update.declarations` | 1 | 2.657 | 2.657 | 2.657 |
| `package.check` | 1 | 1,196.104 | 2.496 | 1,196.104 |
| `package.dependency_fingerprints` | 1 | 2.465 | 2.465 | 2.465 |
| `callable_body.recompute_lifecycle` | 358 | 162.152 | 2.319 | 2.290 |
| `semantic.update.structural_shards` | 1 | 2.260 | 2.260 | 2.260 |
| `callable_body.fingerprint` | 362 | 2.127 | 2.127 | 0.022 |
| `semantic.update.diagnostics` | 1 | 1.853 | 1.853 | 1.853 |
| `compilation` | 1 | 1,104.248 | 1.502 | 1,104.248 |
| `semantic.update.callable_bodies.initial.convergence` | 1 | 43.436 | 1.404 | 43.436 |
| `link` | 1 | 1.373 | 1.373 | 1.373 |
| `semantic.update.generic_headers` | 1 | 1.276 | 1.276 | 1.276 |
| `semantic.update.module_publication_prep` | 1 | 1.089 | 1.089 | 1.089 |
| `callable_body.request` | 362 | 177.728 | 0.968 | 2.444 |
| `semantic.update.module_bindings` | 1 | 0.920 | 0.920 | 0.920 |
| `semantic.body_session.revalidation` | 37 | 32.236 | 0.801 | 2.593 |
| `semantic.update.effects` | 1 | 0.757 | 0.757 | 0.757 |
| `semantic.body_session.witness_revalidation` | 44 | 24.058 | 0.695 | 1.268 |
| `semantic.update.formal_projection` | 1 | 0.650 | 0.650 | 0.650 |
| `semantic.body_session.generic_barrier` | 2 | 2.312 | 0.520 | 2.311 |
| `semantic.body_session.validation_publication` | 362 | 8.855 | 0.431 | 0.089 |
| `semantic.update.source_index` | 1 | 0.420 | 0.420 | 0.420 |
| `semantic.update.inputs` | 1 | 0.291 | 0.291 | 0.291 |
| `archon.project_discovery` | 2 | 0.283 | 0.283 | 0.211 |
| `callable_body.contract_currentness` | 362 | 0.207 | 0.207 | 0.002 |
| `archon.dependency_resolution` | 1 | 0.143 | 0.143 | 0.143 |
| `archon.toolchain_load.total` | 1 | 2,028.163 | 0.071 | 2,028.163 |
| `semantic.update.advisory` | 1 | 0.035 | 0.035 | 0.035 |
| `archon.toolchain_load.definition` | 1 | 0.032 | 0.032 | 0.032 |
| `semantic.update.invalidation` | 1 | 0.031 | 0.031 | 0.031 |
| `callable_body.declaration_contract` | 2 | 0.023 | 0.023 | 0.015 |
| `archon.root_action` | 1 | 1,196.120 | 0.016 | 1,196.120 |
| `semantic.body_session.field_lifecycle` | 3 | 0.010 | 0.010 | 0.004 |
| `semantic.update.module_bodies` | 1 | 73.931 | 0.003 | 73.931 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `semantic.update.callable_bodies.initial` | 1 | 265.587 | 0.001 | 265.587 |
| `semantic.body_session.conformance_settlement` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **3,278.703 ms**
- Recorder time outside root spans: **0.448 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 75 | 4 | 0 | 358 | 69 | 38.235 | 2.121 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 27.535 | 1.839 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 22.369 | 0.495 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 7.997 | 2.959 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 5.262 | 5.262 |
| `callable_definition` | 385 | 69 | 0 | 316 | 0 | 2.338 | 0.042 |
| `linked_name` | 178 | 0 | 0 | 178 | 0 | 2.018 | 0.035 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.629 | 0.021 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.169 | 0.074 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.165 | 0.135 |
| `module_behavior_route` | 138 | 0 | 0 | 138 | 0 | 1.125 | 0.026 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.887 | 0.178 |
| `module_static_bindings` | 185 | 123 | 0 | 62 | 25 | 0.883 | 0.127 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.513 | 0.069 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.351 | 0.013 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.349 | 0.018 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.281 | 0.011 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.258 | 0.021 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.252 | 0.012 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.197 | 0.015 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.161 | 0.026 |
| `linked_interface` | 424 | 387 | 0 | 37 | 0 | 0.147 | 0.011 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.101 | 0.101 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.050 | 0.007 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.016 | 0.016 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.010 | 0.010 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.006 | 0.006 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 17.587 | 0.286 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 38 | 159 | 14.326 | 0.918 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 13 | 29 | 10.491 | 1.711 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 7.270 | 1.245 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 5.824 | 0.466 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 5.656 | 1.839 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 5.365 | 2.959 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 5.262 | 5.262 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 5.185 | 0.562 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.482 | 1.530 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.495 | 0.495 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 3 | 55 | 3.308 | 2.121 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 2.677 | 0.547 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 2 | 15 | 1.463 | 0.763 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 3 | 7 | 1.342 | 0.628 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.108 | 0.074 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 6 | 18 | 1.037 | 0.251 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 161 | 123 | 1.034 | 0.042 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.802 | 0.172 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.773 | 0.023 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 1 | 10 | 0.745 | 0.745 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.585 | 0.016 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.570 | 0.123 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.461 | 0.020 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 1 | 7 | 0.427 | 0.427 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 57 | 54 | 0.362 | 0.013 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.348 | 0.032 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 1 | 16 | 0.338 | 0.338 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.333 | 0.042 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.332 | 0.118 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.319 | 0.050 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 40 | 40 | 0.308 | 0.012 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.285 | 0.016 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 1 | 15 | 0.276 | 0.276 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.274 | 0.025 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 4 | 2 | 0.267 | 0.147 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.245 | 0.013 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 36 | 36 | 0.239 | 0.016 |
| `declaration_shell` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.231 | 0.018 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 30 | 15 | 0.231 | 0.021 |

## Counters

| Counter | Value |
|---|---:|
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
| `callable_body_query_dependency_replay_edges` | 1,694 |
| `callable_body_session_dependency_replay_edges` | 1,694 |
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
| `callable_body_fingerprint_calls` | 362 |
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
| `semantic_db_undo_module_key_entries` | 44 |
| `semantic_callable_body_module_pass_queries` | 38 |
| `callable_body_initial_convergence_admissions` | 35 |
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
| `callable_body_initial_convergence_rounds` | 2 |
| `type_substitution_summary_computations` | 2 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 1,162 | 1,274 | 1.096 | 2 |
| `generic_inference_constraints_per_solve` | 271 | 422 | 1.557 | 5 |
