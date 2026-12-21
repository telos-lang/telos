# Archon performance report summary

- Run: `archon.check.measure.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `89fa9338f45d5be29527602568db8453853e3abb`
- Recorder elapsed: **3,371.438 ms**
- Spans: **3876**
- Query metric rows: **448**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `universe_artifact.section_validation` | 1 | 1,270.129 | 1,270.129 | 1,270.129 |
| `archon.toolchain_load.universe` | 1 | 2,029.395 | 576.028 | 2,029.395 |
| `semantic.update.conformances` | 1 | 396.566 | 396.566 | 396.566 |
| `semantic.update.static_definitions` | 1 | 199.283 | 199.283 | 199.283 |
| `universe_artifact.relocation` | 1 | 125.538 | 125.538 | 125.538 |
| `callable_body.checker` | 358 | 94.190 | 94.190 | 1.859 |
| `archon.command` | 1 | 3,371.034 | 78.371 | 3,371.034 |
| `callable_body.post_checker` | 358 | 75.150 | 75.150 | 0.835 |
| `semantic.update.callable_signatures` | 1 | 73.002 | 73.002 | 73.002 |
| `archon.toolchain_load.universe_digest` | 1 | 53.540 | 53.540 | 53.540 |
| `universe_artifact.container_validation` | 1 | 51.172 | 51.172 | 51.172 |
| `semantic.update.callable_bodies.downstream` | 1 | 48.457 | 48.457 | 48.457 |
| `semantic.body_session.witness_plans` | 2 | 45.172 | 45.172 | 34.108 |
| `semantic.update.declaration_surfaces` | 1 | 39.818 | 39.818 | 39.818 |
| `package.capture.total` | 1 | 1,190.236 | 38.082 | 1,190.236 |
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 178.714 | 32.217 | 178.714 |
| `semantic.update.module_initializers` | 1 | 21.372 | 21.372 | 21.372 |
| `semantic.session_init` | 1 | 19.395 | 19.395 | 19.395 |
| `semantic.update.snapshot_publication` | 1 | 18.681 | 18.681 | 18.681 |
| `package.dependency_admission` | 1 | 15.425 | 15.425 | 15.425 |
| `semantic.update.callable_bodies.initial.main` | 1 | 13.579 | 13.579 | 13.579 |
| `package.executable_finalize` | 1 | 12.048 | 12.048 | 12.048 |
| `source_discovery` | 1 | 11.703 | 11.703 | 11.703 |
| `semantic.body_session.effective_signature_publication` | 330 | 9.300 | 9.300 | 0.100 |
| `package.query_freeze` | 1 | 7.255 | 7.255 | 7.255 |
| `universe_artifact.file_read` | 1 | 6.527 | 6.527 | 6.527 |
| `semantic.update.total` | 1 | 1,096.331 | 5.629 | 1,096.331 |
| `callable_body.preparation` | 362 | 11.729 | 4.845 | 0.457 |
| `callable_body.dependency_replay.session` | 73 | 4.844 | 4.844 | 0.212 |
| `callable_body.dependency_replay.query` | 362 | 4.411 | 4.411 | 0.279 |
| `semantic.update.dependency_graphs` | 1 | 4.300 | 4.300 | 4.300 |
| `callable_body.reuse_validation` | 75 | 3.500 | 3.500 | 0.255 |
| `package.check` | 1 | 1,208.905 | 3.243 | 1,208.905 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 39.182 | 2.895 | 39.182 |
| `semantic.update.declarations` | 1 | 2.688 | 2.688 | 2.688 |
| `callable_body.recompute_lifecycle` | 358 | 171.919 | 2.580 | 2.480 |
| `callable_body.wake_roots` | 9 | 2.461 | 2.461 | 1.641 |
| `package.dependency_fingerprints` | 1 | 2.360 | 2.360 | 2.360 |
| `semantic.update.structural_shards` | 1 | 2.296 | 2.296 | 2.296 |
| `callable_body.fingerprint` | 362 | 2.225 | 2.225 | 0.025 |
| `semantic.update.diagnostics` | 1 | 1.869 | 1.869 | 1.869 |
| `compilation` | 1 | 1,111.441 | 1.538 | 1,111.441 |
| `link` | 1 | 1.524 | 1.524 | 1.524 |
| `semantic.update.callable_bodies.initial.convergence` | 1 | 45.393 | 1.419 | 45.393 |
| `semantic.update.generic_headers` | 1 | 1.215 | 1.215 | 1.215 |
| `semantic.update.module_publication_prep` | 1 | 1.182 | 1.182 | 1.182 |
| `callable_body.request` | 362 | 188.245 | 1.096 | 2.607 |
| `semantic.update.module_bindings` | 1 | 0.871 | 0.871 | 0.871 |
| `semantic.body_session.revalidation` | 37 | 34.633 | 0.866 | 2.864 |
| `semantic.update.effects` | 1 | 0.721 | 0.721 | 0.721 |
| `semantic.update.formal_projection` | 1 | 0.701 | 0.701 | 0.701 |
| `semantic.body_session.witness_revalidation` | 44 | 24.236 | 0.696 | 1.299 |
| `archon.project_discovery` | 2 | 0.550 | 0.550 | 0.474 |
| `semantic.body_session.generic_barrier` | 2 | 2.181 | 0.540 | 2.179 |
| `semantic.body_session.validation_publication` | 362 | 9.773 | 0.473 | 0.101 |
| `semantic.update.source_index` | 1 | 0.426 | 0.426 | 0.426 |
| `semantic.update.inputs` | 1 | 0.314 | 0.314 | 0.314 |
| `callable_body.contract_currentness` | 362 | 0.226 | 0.226 | 0.005 |
| `archon.dependency_resolution` | 1 | 0.145 | 0.145 | 0.145 |
| `archon.toolchain_load.total` | 1 | 2,083.045 | 0.062 | 2,083.045 |
| `archon.toolchain_load.definition` | 1 | 0.049 | 0.049 | 0.049 |
| `semantic.update.invalidation` | 1 | 0.034 | 0.034 | 0.034 |
| `semantic.update.advisory` | 1 | 0.033 | 0.033 | 0.033 |
| `callable_body.declaration_contract` | 2 | 0.022 | 0.022 | 0.014 |
| `archon.root_action` | 1 | 1,208.921 | 0.017 | 1,208.921 |
| `semantic.body_session.field_lifecycle` | 3 | 0.009 | 0.009 | 0.004 |
| `semantic.update.callable_bodies.initial` | 1 | 276.872 | 0.004 | 276.872 |
| `semantic.update.module_bodies` | 1 | 73.753 | 0.002 | 73.753 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `semantic.body_session.conformance_settlement` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **3,371.034 ms**
- Recorder time outside root spans: **0.404 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 75 | 4 | 0 | 358 | 69 | 40.180 | 2.246 |
| `static_constant` | 87 | 0 | 0 | 87 | 87 | 26.582 | 1.171 |
| `effective_witness_route` | 292 | 146 | 0 | 146 | 0 | 23.033 | 0.487 |
| `callable_declaration_contract` | 1126 | 933 | 0 | 339 | 0 | 7.945 | 2.697 |
| `checked_static_body` | 2 | 0 | 0 | 1 | 0 | 5.563 | 5.563 |
| `callable_definition` | 385 | 69 | 0 | 316 | 0 | 2.409 | 0.046 |
| `linked_name` | 178 | 0 | 0 | 178 | 0 | 2.243 | 0.064 |
| `callable_signature` | 145 | 0 | 0 | 669 | 330 | 1.718 | 0.066 |
| `generic_conformance` | 20 | 0 | 0 | 20 | 0 | 1.224 | 0.086 |
| `module_behavior_route` | 138 | 0 | 0 | 138 | 0 | 1.182 | 0.022 |
| `unlinked_interface` | 37 | 0 | 0 | 37 | 0 | 1.081 | 0.135 |
| `module_static_bindings` | 185 | 123 | 0 | 62 | 25 | 0.908 | 0.124 |
| `declaration_surface` | 72 | 0 | 0 | 72 | 0 | 0.887 | 0.185 |
| `hierarchy_edge` | 60 | 0 | 0 | 60 | 0 | 0.513 | 0.073 |
| `constructor_initialization` | 71 | 0 | 0 | 71 | 0 | 0.362 | 0.013 |
| `declaration_shell` | 209 | 149 | 0 | 60 | 0 | 0.340 | 0.013 |
| `data_declaration` | 54 | 0 | 0 | 54 | 0 | 0.311 | 0.017 |
| `module_static_binding_catalog` | 37 | 0 | 0 | 37 | 0 | 0.305 | 0.030 |
| `associated_surface` | 60 | 0 | 0 | 60 | 0 | 0.278 | 0.010 |
| `linked_interface` | 424 | 387 | 0 | 37 | 0 | 0.163 | 0.014 |
| `trait_surface` | 347 | 336 | 0 | 11 | 0 | 0.153 | 0.027 |
| `parsed_module` | 37 | 0 | 0 | 37 | 0 | 0.144 | 0.010 |
| `static_definition` | 1 | 0 | 0 | 1 | 0 | 0.112 | 0.112 |
| `trait_header` | 11 | 0 | 0 | 11 | 0 | 0.080 | 0.029 |
| `enum_declaration` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `enum_requirements` | 1 | 0 | 0 | 1 | 0 | 0.007 | 0.007 |
| `public_export` | 1 | 0 | 0 | 1 | 0 | 0.006 | 0.006 |
| `conformance_dispatch` | 158 | 158 | 0 | 158 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 37 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 18.276 | 0.417 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 38 | 159 | 14.605 | 0.830 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 13 | 29 | 11.720 | 2.093 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 18 | 18 | 7.137 | 1.171 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.prefixes }` | `` | 24 | 24 | 6.030 | 0.482 |
| `checked_static_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 2 | 1 | 5.563 | 5.563 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.base }` | `` | 22 | 22 | 5.307 | 0.571 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 2 | 5.272 | 2.697 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.geometry }` | `` | 7 | 7 | 4.630 | 1.009 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 6 | 4 | 4.393 | 1.443 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 3 | 55 | 3.537 | 2.246 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 24 | 12 | 3.333 | 0.487 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.temperature }` | `` | 7 | 7 | 2.661 | 0.564 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 2 | 15 | 1.482 | 0.768 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.measure }` | `` | 3 | 7 | 1.469 | 0.685 |
| `generic_conformance` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.kind }` | `` | 19 | 19 | 1.174 | 0.086 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 161 | 123 | 1.027 | 0.046 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: algebra.scalar }` | `` | 6 | 18 | 0.969 | 0.230 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.dimensional }` | `` | 1 | 10 | 0.945 | 0.945 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 108 | 54 | 0.804 | 0.026 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 10 | 5 | 0.715 | 0.191 |
| `static_constant` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 8 | 8 | 0.702 | 0.177 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 52 | 106 | 0.583 | 0.018 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.578 | 0.064 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 1 | 7 | 0.465 | 0.465 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 37 | 37 | 0.426 | 0.044 |
| `callable_definition` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: exact.rational }` | `` | 57 | 54 | 0.391 | 0.027 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 40 | 40 | 0.364 | 0.016 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.quantity }` | `` | 40 | 20 | 0.351 | 0.034 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 6 | 3 | 0.337 | 0.120 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.linear }` | `` | 1 | 16 | 0.337 | 0.337 |
| `hierarchy_edge` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.280 | 0.012 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 42 | 21 | 0.279 | 0.023 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 41 | 41 | 0.275 | 0.024 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.si.mechanics }` | `` | 22 | 22 | 0.263 | 0.023 |
| `module_behavior_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.validation }` | `` | 36 | 36 | 0.261 | 0.020 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.expression }` | `` | 1 | 15 | 0.259 | 0.259 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: unit.affine }` | `` | 4 | 2 | 0.254 | 0.138 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: dimension.dimension }` | `` | 18 | 37 | 0.251 | 0.066 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: quantity.point }` | `` | 30 | 15 | 0.245 | 0.021 |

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
