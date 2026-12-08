# Archon performance report summary

- Run: `archon.check.cli.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `89fa9338f45d5be29527602568db8453853e3abb`
- Recorder elapsed: **3,381.629 ms**
- Spans: **3269**
- Query metric rows: **308**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `universe_artifact.section_validation` | 1 | 1,176.224 | 1,176.224 | 1,176.224 |
| `archon.toolchain_load.universe` | 1 | 1,917.951 | 561.843 | 1,917.951 |
| `semantic.update.callable_signatures` | 1 | 524.490 | 524.490 | 524.490 |
| `callable_body.checker` | 263 | 505.904 | 505.904 | 28.755 |
| `universe_artifact.relocation` | 1 | 124.159 | 124.159 | 124.159 |
| `callable_body.post_checker` | 263 | 80.602 | 80.602 | 5.573 |
| `archon.toolchain_load.universe_digest` | 1 | 52.531 | 52.531 | 52.531 |
| `universe_artifact.container_validation` | 1 | 49.111 | 49.111 | 49.111 |
| `semantic.update.conformances` | 1 | 47.403 | 47.403 | 47.403 |
| `archon.command` | 1 | 3,381.264 | 36.785 | 3,381.264 |
| `package.capture.total` | 1 | 1,357.354 | 32.698 | 1,357.354 |
| `semantic.update.snapshot_publication` | 1 | 19.538 | 19.538 | 19.538 |
| `semantic.session_init` | 1 | 18.520 | 18.520 | 18.520 |
| `semantic.update.declaration_surfaces` | 1 | 18.254 | 18.254 | 18.254 |
| `package.dependency_admission` | 1 | 13.761 | 13.761 | 13.761 |
| `package.executable_finalize` | 1 | 12.352 | 12.352 | 12.352 |
| `semantic.update.callable_bodies.initial.convergence` | 1 | 361.508 | 9.148 | 361.508 |
| `semantic.update.callable_bodies.downstream` | 1 | 8.885 | 8.885 | 8.885 |
| `universe_artifact.file_read` | 1 | 6.613 | 6.613 | 6.613 |
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 277.899 | 6.182 | 277.899 |
| `semantic.body_session.effective_signature_publication` | 179 | 5.954 | 5.954 | 0.091 |
| `semantic.body_session.witness_plans` | 2 | 5.111 | 5.111 | 3.878 |
| `callable_body.dependency_replay.session` | 154 | 5.069 | 5.069 | 0.342 |
| `callable_body.preparation` | 263 | 13.364 | 4.927 | 0.502 |
| `source_discovery` | 1 | 4.224 | 4.224 | 4.224 |
| `package.query_freeze` | 1 | 4.068 | 4.068 | 4.068 |
| `callable_body.dependency_replay.query` | 263 | 4.051 | 4.051 | 0.253 |
| `semantic.update.static_definitions` | 1 | 3.954 | 3.954 | 3.954 |
| `callable_body.fingerprint` | 263 | 3.596 | 3.596 | 0.071 |
| `semantic.body_session.revalidation` | 154 | 486.033 | 3.227 | 30.438 |
| `callable_body.recompute_lifecycle` | 263 | 589.705 | 3.199 | 32.445 |
| `callable_body.reuse_validation` | 253 | 3.154 | 3.154 | 0.199 |
| `semantic.update.total` | 1 | 1,282.062 | 2.679 | 1,282.062 |
| `package.check` | 1 | 1,373.480 | 2.363 | 1,373.480 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 7.006 | 2.125 | 7.006 |
| `package.dependency_fingerprints` | 1 | 2.105 | 2.105 | 2.105 |
| `semantic.update.declarations` | 1 | 1.955 | 1.955 | 1.955 |
| `semantic.update.dependency_graphs` | 1 | 1.647 | 1.647 | 1.647 |
| `semantic.update.diagnostics` | 1 | 1.457 | 1.457 | 1.457 |
| `callable_body.wake_roots` | 9 | 1.447 | 1.447 | 0.756 |
| `semantic.update.generic_headers` | 1 | 1.330 | 1.330 | 1.330 |
| `semantic.update.structural_shards` | 1 | 1.165 | 1.165 | 1.165 |
| `semantic.update.callable_bodies.initial.main` | 1 | 0.962 | 0.962 | 0.962 |
| `callable_body.request` | 263 | 607.002 | 0.778 | 32.558 |
| `compilation` | 1 | 1,295.739 | 0.682 | 1,295.739 |
| `link` | 1 | 0.643 | 0.643 | 0.643 |
| `callable_body.declaration_contract` | 99 | 0.633 | 0.633 | 0.024 |
| `semantic.update.module_publication_prep` | 1 | 0.534 | 0.534 | 0.534 |
| `semantic.body_session.validation_publication` | 255 | 6.385 | 0.432 | 0.109 |
| `semantic.body_session.field_lifecycle` | 5 | 0.430 | 0.430 | 0.103 |
| `semantic.update.effects` | 1 | 0.374 | 0.374 | 0.374 |
| `semantic.update.module_initializers` | 1 | 0.331 | 0.331 | 0.331 |
| `archon.project_discovery` | 2 | 0.275 | 0.275 | 0.212 |
| `semantic.update.source_index` | 1 | 0.254 | 0.254 | 0.254 |
| `semantic.body_session.generic_barrier` | 2 | 1.004 | 0.248 | 1.003 |
| `semantic.update.inputs` | 1 | 0.159 | 0.159 | 0.159 |
| `callable_body.contract_currentness` | 263 | 0.157 | 0.157 | 0.015 |
| `semantic.update.formal_projection` | 1 | 0.146 | 0.146 | 0.146 |
| `archon.dependency_resolution` | 1 | 0.143 | 0.143 | 0.143 |
| `semantic.update.module_bindings` | 1 | 0.089 | 0.089 | 0.089 |
| `archon.toolchain_load.total` | 1 | 1,970.564 | 0.051 | 1,970.564 |
| `semantic.body_session.witness_revalidation` | 1 | 1.088 | 0.038 | 1.088 |
| `archon.toolchain_load.definition` | 1 | 0.031 | 0.031 | 0.031 |
| `semantic.update.advisory` | 1 | 0.021 | 0.021 | 0.021 |
| `semantic.update.invalidation` | 1 | 0.020 | 0.020 | 0.020 |
| `archon.root_action` | 1 | 1,373.497 | 0.017 | 1,373.497 |
| `package.graph_realization` | 1 | 0.002 | 0.002 | 0.002 |
| `semantic.update.module_bodies` | 1 | 11.297 | 0.001 | 11.297 |
| `semantic.update.callable_bodies.initial` | 1 | 647.377 | 0.001 | 647.377 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **3,381.264 ms**
- Recorder time outside root spans: **0.366 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 253 | 0 | 0 | 255 | 103 | 581.673 | 31.966 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 349.825 | 6.637 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 102.112 | 3.245 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 12.991 | 1.234 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.763 | 1.325 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.070 | 0.557 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.443 | 0.041 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 2.263 | 0.088 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.551 | 0.016 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.498 | 0.138 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.329 | 0.022 |
| `callable_definition` | 46 | 1 | 0 | 45 | 0 | 0.231 | 0.015 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.184 | 0.010 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.163 | 0.010 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.159 | 0.011 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.087 | 0.008 |
| `module_static_bindings` | 85 | 68 | 0 | 17 | 0 | 0.087 | 0.020 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.065 | 0.008 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.053 | 0.006 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.050 | 0.010 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.048 | 0.006 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.043 | 0.004 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.038 | 0.007 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.033 | 0.022 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.010 | 0.006 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 69 | 68 | 208.447 | 31.966 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 11 | 11 | 81.972 | 20.441 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 77.138 | 6.637 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 16 | 16 | 70.742 | 9.327 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 67.122 | 3.447 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 37 | 34 | 65.596 | 5.565 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 55.074 | 2.609 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 3 | 3 | 41.070 | 15.010 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 35.929 | 3.245 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 15 | 13 | 32.885 | 7.756 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 29.016 | 2.527 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 28.755 | 2.400 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 27.864 | 2.855 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 31 | 31 | 26.334 | 4.195 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 23.835 | 2.744 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 21.824 | 2.294 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 17.944 | 2.417 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 17.598 | 2.537 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 13 | 19 | 15.147 | 10.385 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 14.069 | 2.228 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 13 | 13 | 13.156 | 2.384 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 12.841 | 1.234 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 8 | 7 | 12.392 | 4.286 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 35 | 35 | 11.985 | 0.841 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 10.763 | 2.491 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 5.659 | 1.940 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 4.314 | 2.270 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 4.314 | 2.255 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 4.212 | 2.117 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 2.867 | 0.557 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 2.387 | 2.346 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 2.025 | 2.025 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 1.947 | 1.185 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 1.876 | 1.839 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.513 | 1.325 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.843 | 0.752 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.719 | 0.400 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.495 | 0.454 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 26 | 50 | 0.431 | 0.037 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.423 | 0.026 |

## Counters

| Counter | Value |
|---|---:|
| `type_normalization_calls` | 161,197 |
| `type_store_intern_requests` | 153,227 |
| `type_store_intern_hits` | 148,485 |
| `flow_fields_visited` | 10,448 |
| `flow_bindings_visited` | 8,690 |
| `conformance_bucket_reads` | 7,412 |
| `type_relation_memo_misses` | 7,040 |
| `type_relation_pairs_evaluated` | 7,040 |
| `type_relation_steps` | 7,040 |
| `flow_fixpoint_entries_visited` | 5,489 |
| `type_substitution_nodes_visited` | 5,015 |
| `type_store_intern_misses` | 4,742 |
| `type_relation_subtype_checks` | 4,664 |
| `canonical_query.immutable_hits` | 3,504 |
| `relation_hit_assumption_hashes` | 3,467 |
| `semantic_db_undo_dependency_entries` | 2,264 |
| `flow_states_joined` | 2,240 |
| `callable_body_query_dependency_replay_edges` | 2,179 |
| `callable_body_session_dependency_replay_edges` | 2,179 |
| `conformance_contributions_examined` | 1,809 |
| `generic_inference_constraints_visited` | 1,751 |
| `generic_inference_solve_calls` | 1,592 |
| `canonical_query.total_rows_examined` | 1,414 |
| `semantic_db_undo_dependency_forward_entries` | 1,414 |
| `semantic_db_undo_product_entries` | 1,414 |
| `semantic_db_undo_query_state_entries` | 1,414 |
| `semantic_db_undo_last_known_good_entries` | 1,395 |
| `generic_inference_constraints_generated` | 1,291 |
| `flow_join_calls` | 1,060 |
| `semantic_db_undo_dependency_reverse_entries` | 850 |
| `canonical_query.ready_eligible` | 796 |
| `type_relation_assignability_checks` | 770 |
| `flow_fixpoint_key_builds` | 746 |
| `trait_surfaces_examined` | 652 |
| `flow_widen_bindings_visited` | 622 |
| `generic_inference_sessions` | 569 |
| `canonical_query.rejected` | 558 |
| `generic_conformance_proof_attempts` | 546 |
| `generic_inference_constraints_requeued` | 460 |
| `canonical_query_rejected_unsupported_query_kind` | 361 |
| `callable_body_declaration_contract_currentness_checks` | 263 |
| `callable_body_declaration_contract_observations` | 263 |
| `callable_body_fingerprint_calls` | 263 |
| `callable_body_fingerprint_initial_calls` | 263 |
| `callable_body_requests` | 263 |
| `callable_body_recomputed` | 255 |
| `flow_facts_visited` | 212 |
| `flow_loop_probes` | 187 |
| `flow_widen_calls` | 186 |
| `canonical_query_rejected_negative_local_candidate_set` | 178 |
| `callable_body_initial_convergence_admissions` | 103 |
| `semantic_callable_body_downstream_pass_queries` | 103 |
| `callable_body_declaration_contract_acquisitions` | 99 |
| `type_substitution_summary_hits` | 92 |
| `semantic_db_undo_module_key_entries` | 29 |
| `canonical_query_rejected_final_aggregate_mismatch` | 19 |
| `semantic_reverse_closure_nodes_visited` | 18 |
| `semantic_reverse_closure_seeds` | 18 |
| `generic_conformance_proof_queries` | 11 |
| `type_substitution_summary_computations` | 11 |
| `callable_body_blocked` | 8 |
| `callable_body_initial_convergence_rounds` | 4 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 546 | 738 | 1.352 | 2 |
| `generic_inference_constraints_per_solve` | 1,592 | 3,887 | 2.442 | 21 |
