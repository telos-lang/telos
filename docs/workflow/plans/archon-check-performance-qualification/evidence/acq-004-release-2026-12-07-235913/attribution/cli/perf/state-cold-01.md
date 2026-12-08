# Archon performance report summary

- Run: `archon.check.cli.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `89fa9338f45d5be29527602568db8453853e3abb`
- Recorder elapsed: **3,609.470 ms**
- Spans: **3269**
- Query metric rows: **308**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `universe_artifact.section_validation` | 1 | 1,171.828 | 1,171.828 | 1,171.828 |
| `archon.toolchain_load.universe` | 1 | 1,944.190 | 591.194 | 1,944.190 |
| `callable_body.checker` | 263 | 561.399 | 561.399 | 31.833 |
| `semantic.update.callable_signatures` | 1 | 490.359 | 490.359 | 490.359 |
| `archon.command` | 1 | 3,609.169 | 184.616 | 3,609.169 |
| `universe_artifact.relocation` | 1 | 124.266 | 124.266 | 124.266 |
| `callable_body.post_checker` | 263 | 90.500 | 90.500 | 6.046 |
| `archon.toolchain_load.universe_digest` | 1 | 61.770 | 61.770 | 61.770 |
| `semantic.update.conformances` | 1 | 52.308 | 52.308 | 52.308 |
| `universe_artifact.container_validation` | 1 | 49.969 | 49.969 | 49.969 |
| `package.capture.total` | 1 | 1,398.516 | 31.726 | 1,398.516 |
| `semantic.update.snapshot_publication` | 1 | 18.845 | 18.845 | 18.845 |
| `semantic.session_init` | 1 | 18.830 | 18.830 | 18.830 |
| `semantic.update.declaration_surfaces` | 1 | 18.353 | 18.353 | 18.353 |
| `package.dependency_admission` | 1 | 13.672 | 13.672 | 13.672 |
| `package.executable_finalize` | 1 | 12.621 | 12.621 | 12.621 |
| `semantic.update.callable_bodies.initial.convergence` | 1 | 391.270 | 9.179 | 391.270 |
| `universe_artifact.file_read` | 1 | 6.932 | 6.932 | 6.932 |
| `source_discovery` | 1 | 6.732 | 6.732 | 6.732 |
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 317.321 | 6.702 | 317.321 |
| `semantic.body_session.effective_signature_publication` | 179 | 6.556 | 6.556 | 0.101 |
| `semantic.update.callable_bodies.downstream` | 1 | 6.464 | 6.464 | 6.464 |
| `semantic.body_session.witness_plans` | 2 | 5.692 | 5.692 | 4.244 |
| `callable_body.dependency_replay.session` | 154 | 5.449 | 5.449 | 0.329 |
| `callable_body.preparation` | 263 | 14.454 | 5.260 | 0.574 |
| `package.query_freeze` | 1 | 4.495 | 4.495 | 4.495 |
| `callable_body.fingerprint` | 263 | 4.136 | 4.136 | 0.082 |
| `callable_body.dependency_replay.query` | 263 | 4.112 | 4.112 | 0.216 |
| `semantic.update.static_definitions` | 1 | 3.751 | 3.751 | 3.751 |
| `semantic.body_session.revalidation` | 154 | 533.873 | 3.600 | 33.159 |
| `callable_body.recompute_lifecycle` | 263 | 655.285 | 3.386 | 37.880 |
| `package.check` | 1 | 1,415.519 | 3.319 | 1,415.519 |
| `callable_body.reuse_validation` | 253 | 3.085 | 3.085 | 0.181 |
| `semantic.update.total` | 1 | 1,320.428 | 3.079 | 1,320.428 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 7.798 | 2.320 | 7.798 |
| `archon.project_discovery` | 2 | 2.250 | 2.250 | 2.147 |
| `package.dependency_fingerprints` | 1 | 2.194 | 2.194 | 2.194 |
| `semantic.update.declarations` | 1 | 2.111 | 2.111 | 2.111 |
| `semantic.update.dependency_graphs` | 1 | 1.905 | 1.905 | 1.905 |
| `callable_body.wake_roots` | 9 | 1.569 | 1.569 | 0.830 |
| `semantic.update.generic_headers` | 1 | 1.446 | 1.446 | 1.446 |
| `semantic.update.structural_shards` | 1 | 1.434 | 1.434 | 1.434 |
| `callable_body.request` | 263 | 673.850 | 1.025 | 38.020 |
| `semantic.update.diagnostics` | 1 | 0.943 | 0.943 | 0.943 |
| `semantic.update.callable_bodies.initial.main` | 1 | 0.819 | 0.819 | 0.819 |
| `compilation` | 1 | 1,334.539 | 0.775 | 1,334.539 |
| `callable_body.declaration_contract` | 99 | 0.773 | 0.773 | 0.022 |
| `link` | 1 | 0.714 | 0.714 | 0.714 |
| `semantic.body_session.validation_publication` | 255 | 7.127 | 0.572 | 0.108 |
| `semantic.update.module_publication_prep` | 1 | 0.477 | 0.477 | 0.477 |
| `semantic.update.effects` | 1 | 0.474 | 0.474 | 0.474 |
| `semantic.body_session.field_lifecycle` | 5 | 0.450 | 0.450 | 0.108 |
| `archon.dependency_resolution` | 1 | 0.407 | 0.407 | 0.407 |
| `semantic.body_session.generic_barrier` | 2 | 1.234 | 0.404 | 1.233 |
| `semantic.update.module_initializers` | 1 | 0.314 | 0.314 | 0.314 |
| `semantic.update.source_index` | 1 | 0.281 | 0.281 | 0.281 |
| `semantic.update.inputs` | 1 | 0.249 | 0.249 | 0.249 |
| `archon.toolchain_load.definition` | 1 | 0.230 | 0.230 | 0.230 |
| `semantic.update.formal_projection` | 1 | 0.199 | 0.199 | 0.199 |
| `callable_body.contract_currentness` | 263 | 0.174 | 0.174 | 0.013 |
| `semantic.update.invalidation` | 1 | 0.114 | 0.114 | 0.114 |
| `archon.root_action` | 1 | 1,415.619 | 0.100 | 1,415.619 |
| `archon.toolchain_load.total` | 1 | 2,006.277 | 0.087 | 2,006.277 |
| `semantic.update.module_bindings` | 1 | 0.071 | 0.071 | 0.071 |
| `semantic.body_session.witness_revalidation` | 1 | 1.347 | 0.046 | 1.347 |
| `semantic.update.advisory` | 1 | 0.043 | 0.043 | 0.043 |
| `package.graph_realization` | 1 | 0.012 | 0.012 | 0.012 |
| `semantic.update.module_bodies` | 1 | 8.270 | 0.001 | 8.270 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |
| `semantic.update.callable_bodies.initial` | 1 | 717.209 | 0.001 | 717.209 |

## Recorder coverage

- Root-span union: **3,609.169 ms**
- Recorder time outside root spans: **0.300 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 253 | 0 | 0 | 255 | 103 | 645.989 | 37.379 |
| `callable_declaration_contract` | 564 | 347 | 0 | 222 | 0 | 329.461 | 2.756 |
| `field_signature` | 47 | 0 | 0 | 47 | 0 | 94.144 | 2.390 |
| `generic_conformance` | 15 | 0 | 0 | 37 | 0 | 14.240 | 1.563 |
| `declaration_surface` | 53 | 0 | 0 | 53 | 1 | 4.745 | 1.198 |
| `effective_witness_route` | 14 | 7 | 0 | 7 | 0 | 3.211 | 0.583 |
| `linked_name` | 200 | 0 | 0 | 200 | 0 | 2.726 | 0.045 |
| `callable_signature` | 177 | 0 | 0 | 401 | 179 | 2.252 | 0.030 |
| `module_behavior_route` | 80 | 0 | 0 | 80 | 0 | 0.692 | 0.054 |
| `unlinked_interface` | 17 | 0 | 0 | 17 | 0 | 0.473 | 0.129 |
| `hierarchy_edge` | 40 | 0 | 0 | 40 | 0 | 0.388 | 0.055 |
| `callable_definition` | 46 | 1 | 0 | 45 | 0 | 0.269 | 0.019 |
| `constructor_initialization` | 44 | 0 | 0 | 44 | 0 | 0.210 | 0.014 |
| `associated_surface` | 40 | 0 | 0 | 40 | 0 | 0.186 | 0.013 |
| `declaration_shell` | 208 | 168 | 0 | 40 | 0 | 0.185 | 0.017 |
| `data_declaration` | 21 | 0 | 0 | 21 | 0 | 0.099 | 0.011 |
| `module_static_bindings` | 85 | 68 | 0 | 17 | 0 | 0.082 | 0.011 |
| `public_export` | 13 | 0 | 0 | 13 | 0 | 0.081 | 0.009 |
| `enum_declaration` | 9 | 0 | 0 | 9 | 0 | 0.053 | 0.010 |
| `linked_interface` | 476 | 459 | 0 | 17 | 0 | 0.049 | 0.006 |
| `enum_requirements` | 9 | 0 | 0 | 9 | 0 | 0.048 | 0.010 |
| `module_static_binding_catalog` | 17 | 0 | 0 | 17 | 0 | 0.047 | 0.006 |
| `parsed_module` | 17 | 0 | 0 | 17 | 0 | 0.044 | 0.006 |
| `trait_surface` | 75 | 6 | 0 | 2 | 0 | 0.022 | 0.013 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.006 | 0.004 |
| `conformance_dispatch` | 18 | 18 | 0 | 18 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 2 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 69 | 68 | 233.310 | 37.379 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 11 | 11 | 88.357 | 19.439 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 16 | 16 | 75.833 | 9.950 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 37 | 34 | 74.008 | 6.766 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 75 | 29 | 63.759 | 2.511 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 78 | 26 | 59.101 | 2.629 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 103 | 42 | 55.695 | 2.692 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 3 | 3 | 44.342 | 16.321 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 15 | 13 | 37.711 | 8.319 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 31 | 31 | 31.783 | 5.072 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 66 | 21 | 29.307 | 2.756 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 16 | 16 | 29.147 | 2.148 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 46 | 17 | 28.786 | 2.281 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 31 | 13 | 28.282 | 2.371 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 11 | 11 | 23.592 | 2.390 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 10 | 10 | 19.802 | 2.267 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 29 | 11 | 17.309 | 2.558 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 13 | 19 | 16.779 | 11.245 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: scanner }` | `` | 20 | 10 | 16.713 | 2.436 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 21 | 7 | 15.378 | 2.347 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 13 | 13 | 14.601 | 2.464 |
| `generic_conformance` | `workspace` | `ModuleId { project: Universe, path: iteration.iterate }` | `` | 11 | 11 | 14.072 | 1.563 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 8 | 7 | 13.538 | 4.621 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 35 | 35 | 13.347 | 1.249 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: help }` | `` | 10 | 5 | 10.626 | 2.293 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 3 | 3 | 6.263 | 2.258 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: raw_matches }` | `` | 2 | 2 | 4.627 | 2.334 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 2 | 2 | 4.472 | 2.248 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: catalog }` | `` | 2 | 2 | 4.179 | 2.134 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: value }` | `` | 12 | 6 | 3.028 | 0.583 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 2 | 3 | 2.381 | 1.401 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: command }` | `` | 13 | 6 | 2.310 | 2.275 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: decoder }` | `` | 1 | 1 | 2.062 | 2.062 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: completion }` | `` | 14 | 7 | 1.943 | 1.901 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: builder }` | `` | 2 | 2 | 1.428 | 1.198 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 7 | 7 | 0.913 | 0.822 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: binding }` | `` | 2 | 2 | 0.589 | 0.363 |
| `linked_name` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 29 | 29 | 0.525 | 0.039 |
| `declaration_surface` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: cli }` | `` | 2 | 2 | 0.479 | 0.429 |
| `callable_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2386417290)), path: schema }` | `` | 26 | 93 | 0.387 | 0.021 |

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
