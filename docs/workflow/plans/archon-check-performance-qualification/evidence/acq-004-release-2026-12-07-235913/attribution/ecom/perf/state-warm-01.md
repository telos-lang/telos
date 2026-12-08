# Archon performance report summary

- Run: `archon.check.ecom.state-warm.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `89fa9338f45d5be29527602568db8453853e3abb`
- Recorder elapsed: **5,177.766 ms**
- Spans: **4551**
- Query metric rows: **882**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `universe_artifact.section_validation` | 1 | 1,207.679 | 1,207.679 | 1,207.679 |
| `archon.root_action` | 1 | 3,077.630 | 717.174 | 3,077.630 |
| `archon.toolchain_load.universe` | 1 | 1,989.185 | 593.461 | 1,989.185 |
| `semantic.update.callable_signatures` | 1 | 516.201 | 516.201 | 516.201 |
| `package.dependency_admission` | 1 | 408.290 | 408.290 | 408.290 |
| `callable_body.checker` | 362 | 391.684 | 391.684 | 11.615 |
| `semantic.update.conformances` | 1 | 190.890 | 190.890 | 190.890 |
| `callable_body.post_checker` | 362 | 173.467 | 173.467 | 2.145 |
| `universe_artifact.relocation` | 1 | 129.033 | 129.033 | 129.033 |
| `semantic.update.callable_bodies.downstream` | 1 | 111.495 | 111.495 | 111.495 |
| `semantic.update.static_definitions` | 1 | 109.593 | 109.593 | 109.593 |
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 564.619 | 99.976 | 564.619 |
| `archon.toolchain_load.universe_digest` | 1 | 69.541 | 69.541 | 69.541 |
| `package.capture.total` | 1 | 1,890.985 | 54.193 | 1,890.985 |
| `universe_artifact.container_validation` | 1 | 50.688 | 50.688 | 50.688 |
| `semantic.update.snapshot_publication` | 1 | 47.897 | 47.897 | 47.897 |
| `archon.command` | 1 | 5,177.346 | 39.305 | 5,177.346 |
| `package.executable_finalize` | 1 | 36.087 | 36.087 | 36.087 |
| `package.check` | 1 | 2,360.455 | 35.443 | 2,360.455 |
| `semantic.session_init` | 1 | 30.289 | 30.289 | 30.289 |
| `semantic.update.declaration_surfaces` | 1 | 28.870 | 28.870 | 28.870 |
| `package.graph_realization` | 1 | 25.738 | 25.738 | 25.738 |
| `package.query_freeze` | 1 | 13.973 | 13.973 | 13.973 |
| `semantic.body_session.effective_signature_publication` | 309 | 11.291 | 11.291 | 0.157 |
| `semantic.body_session.witness_plans` | 2 | 10.581 | 10.581 | 7.630 |
| `source_discovery` | 1 | 10.477 | 10.477 | 10.477 |
| `semantic.update.generic_headers` | 1 | 10.372 | 10.372 | 10.372 |
| `callable_body.dependency_replay.session` | 269 | 10.011 | 10.011 | 0.342 |
| `semantic.update.module_initializers` | 1 | 9.877 | 9.877 | 9.877 |
| `semantic.update.total` | 1 | 1,735.589 | 8.591 | 1,735.589 |
| `universe_artifact.file_read` | 1 | 8.323 | 8.323 | 8.323 |
| `callable_body.dependency_replay.query` | 379 | 7.166 | 7.166 | 0.224 |
| `callable_body.preparation` | 379 | 18.242 | 6.508 | 0.412 |
| `semantic.update.callable_bodies.initial.main` | 1 | 6.429 | 6.429 | 6.429 |
| `callable_body.recompute_lifecycle` | 362 | 571.278 | 6.127 | 12.648 |
| `callable_body.wake_roots` | 11 | 5.596 | 5.596 | 2.993 |
| `semantic.update.declarations` | 1 | 5.449 | 5.449 | 5.449 |
| `semantic.update.dependency_graphs` | 1 | 4.940 | 4.940 | 4.940 |
| `callable_body.reuse_validation` | 269 | 4.792 | 4.792 | 0.204 |
| `callable_body.fingerprint` | 379 | 4.251 | 4.251 | 0.079 |
| `package.dependency_fingerprints` | 1 | 4.056 | 4.056 | 4.056 |
| `semantic.update.diagnostics` | 1 | 3.731 | 3.731 | 3.731 |
| `semantic.body_session.revalidation` | 265 | 510.693 | 3.319 | 12.946 |
| `link` | 1 | 3.294 | 3.294 | 3.294 |
| `semantic.update.callable_bodies.initial.convergence` | 1 | 94.045 | 3.265 | 94.045 |
| `compilation` | 1 | 1,777.999 | 3.029 | 1,777.999 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 14.306 | 2.948 | 14.306 |
| `semantic.update.structural_shards` | 1 | 2.509 | 2.509 | 2.509 |
| `semantic.update.module_publication_prep` | 1 | 2.142 | 2.142 | 2.142 |
| `callable_body.request` | 379 | 595.781 | 1.469 | 12.680 |
| `semantic.update.effects` | 1 | 1.432 | 1.432 | 1.432 |
| `semantic.body_session.generic_barrier` | 2 | 3.730 | 1.225 | 3.729 |
| `archon.dependency_resolution` | 1 | 0.873 | 0.873 | 0.873 |
| `semantic.body_session.validation_publication` | 379 | 11.980 | 0.689 | 0.160 |
| `semantic.update.module_bindings` | 1 | 0.616 | 0.616 | 0.616 |
| `archon.project_discovery` | 2 | 0.583 | 0.583 | 0.442 |
| `semantic.update.inputs` | 1 | 0.575 | 0.575 | 0.575 |
| `semantic.update.formal_projection` | 1 | 0.515 | 0.515 | 0.515 |
| `semantic.update.source_index` | 1 | 0.419 | 0.419 | 0.419 |
| `callable_body.contract_currentness` | 379 | 0.318 | 0.318 | 0.004 |
| `semantic.body_session.witness_revalidation` | 6 | 3.449 | 0.179 | 1.395 |
| `archon.toolchain_load.definition` | 1 | 0.147 | 0.147 | 0.147 |
| `archon.toolchain_load.total` | 1 | 2,058.955 | 0.082 | 2,058.955 |
| `semantic.update.invalidation` | 1 | 0.041 | 0.041 | 0.041 |
| `semantic.update.advisory` | 1 | 0.030 | 0.030 | 0.030 |
| `semantic.body_session.field_lifecycle` | 5 | 0.007 | 0.007 | 0.003 |
| `semantic.update.module_bodies` | 1 | 127.865 | 0.003 | 127.865 |
| `semantic.update.callable_bodies.initial` | 1 | 679.401 | 0.001 | 679.401 |
| `semantic.body_session.conformance_settlement` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **5,177.346 ms**
- Recorder time outside root spans: **0.421 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 269 | 17 | 0 | 362 | 64 | 473.550 | 12.631 |
| `callable_declaration_contract` | 1465 | 738 | 0 | 680 | 0 | 419.392 | 4.773 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 28.472 | 0.536 |
| `linked_name` | 1008 | 0 | 0 | 1008 | 0 | 11.646 | 0.071 |
| `static_constant` | 38 | 0 | 0 | 38 | 38 | 7.993 | 0.594 |
| `callable_signature` | 415 | 0 | 0 | 989 | 309 | 5.071 | 0.056 |
| `module_behavior_route` | 612 | 0 | 0 | 612 | 0 | 5.020 | 0.040 |
| `effective_witness_route` | 66 | 33 | 0 | 33 | 0 | 4.501 | 0.296 |
| `generic_conformance` | 54 | 0 | 0 | 56 | 0 | 4.329 | 0.256 |
| `declaration_surface` | 202 | 0 | 0 | 202 | 6 | 2.364 | 0.049 |
| `callable_definition` | 376 | 26 | 0 | 350 | 0 | 2.260 | 0.028 |
| `unlinked_interface` | 40 | 0 | 0 | 40 | 0 | 1.929 | 0.260 |
| `hierarchy_edge` | 184 | 0 | 0 | 184 | 0 | 1.120 | 0.015 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.005 | 0.093 |
| `declaration_shell` | 329 | 141 | 0 | 188 | 0 | 0.958 | 0.017 |
| `constructor_initialization` | 188 | 0 | 0 | 188 | 0 | 0.902 | 0.013 |
| `associated_surface` | 184 | 0 | 0 | 184 | 0 | 0.834 | 0.018 |
| `data_declaration` | 130 | 0 | 0 | 130 | 0 | 0.656 | 0.011 |
| `module_static_bindings` | 200 | 143 | 0 | 57 | 17 | 0.594 | 0.051 |
| `enum_declaration` | 54 | 0 | 0 | 54 | 0 | 0.388 | 0.021 |
| `public_export` | 40 | 0 | 0 | 40 | 0 | 0.310 | 0.016 |
| `enum_requirements` | 54 | 0 | 0 | 54 | 0 | 0.310 | 0.015 |
| `module_static_binding_catalog` | 40 | 0 | 0 | 40 | 0 | 0.169 | 0.015 |
| `linked_interface` | 1561 | 1521 | 0 | 40 | 0 | 0.135 | 0.007 |
| `parsed_module` | 40 | 0 | 0 | 40 | 0 | 0.132 | 0.008 |
| `checked_static_body` | 8 | 0 | 0 | 4 | 0 | 0.073 | 0.033 |
| `static_definition` | 4 | 0 | 0 | 4 | 0 | 0.023 | 0.008 |
| `trait_surface` | 106 | 12 | 0 | 2 | 0 | 0.022 | 0.013 |
| `trait_header` | 2 | 0 | 0 | 2 | 0 | 0.013 | 0.008 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 40 | 0 | 0.000 | 0.000 |
| `conformance_dispatch` | 24 | 24 | 0 | 24 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 9 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 35 | 42 | 57.508 | 7.536 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 56.168 | 2.933 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 13 | 13 | 40.433 | 12.066 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 12 | 10 | 39.737 | 6.843 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 27.613 | 2.415 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 26.086 | 2.763 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 23.750 | 5.972 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 13 | 16 | 22.909 | 5.702 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 8 | 7 | 22.579 | 4.630 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: properties }` | `` | 2 | 2 | 17.588 | 12.631 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 22 | 11 | 17.495 | 2.757 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 44 | 22 | 16.428 | 2.555 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 16 | 8 | 16.321 | 2.213 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 54 | 27 | 16.021 | 2.471 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fiscal }` | `` | 50 | 25 | 15.703 | 2.511 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: sales }` | `` | 8 | 11 | 15.341 | 3.791 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 16 | 21 | 15.273 | 2.899 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commands }` | `` | 5 | 5 | 14.982 | 5.385 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: packaging_units }` | `` | 9 | 18 | 14.633 | 5.346 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 50 | 25 | 14.306 | 2.490 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 13 | 18 | 14.135 | 1.724 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 13 | 14 | 13.839 | 2.124 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: accounting }` | `` | 50 | 25 | 13.491 | 2.448 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 48 | 24 | 13.350 | 2.392 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: documents }` | `` | 8 | 10 | 12.720 | 2.394 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 70 | 35 | 12.508 | 2.671 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 8 | 8 | 12.007 | 2.784 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: dispatch_pricing }` | `` | 26 | 13 | 11.622 | 2.662 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: events }` | `` | 56 | 28 | 11.390 | 4.773 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: stress }` | `` | 10 | 5 | 11.007 | 2.358 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: schema }` | `` | 16 | 8 | 10.419 | 2.314 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 28 | 14 | 10.404 | 2.426 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: procurement }` | `` | 5 | 6 | 10.114 | 2.520 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: repository }` | `` | 8 | 12 | 9.637 | 2.471 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: pricing }` | `` | 4 | 4 | 9.489 | 4.986 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: logistics_measure }` | `` | 4 | 5 | 9.164 | 3.127 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: pricing }` | `` | 30 | 15 | 9.120 | 2.390 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: policies }` | `` | 14 | 7 | 8.692 | 2.309 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: historical_pricing }` | `` | 14 | 7 | 8.676 | 2.419 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 30 | 15 | 8.492 | 2.405 |

## Counters

| Counter | Value |
|---|---:|
| `type_store_intern_requests` | 99,469 |
| `type_store_intern_hits` | 90,790 |
| `type_normalization_calls` | 23,416 |
| `conformance_contributions_examined` | 13,725 |
| `type_substitution_nodes_visited` | 13,694 |
| `type_relation_memo_misses` | 13,448 |
| `type_relation_pairs_evaluated` | 13,448 |
| `type_relation_steps` | 13,448 |
| `conformance_bucket_reads` | 9,652 |
| `type_relation_subtype_checks` | 9,034 |
| `semantic_db_undo_dependency_entries` | 8,868 |
| `type_store_intern_misses` | 8,679 |
| `flow_bindings_visited` | 6,066 |
| `canonical_query.total_rows_examined` | 5,384 |
| `semantic_db_undo_dependency_forward_entries` | 5,384 |
| `semantic_db_undo_product_entries` | 5,384 |
| `semantic_db_undo_query_state_entries` | 5,384 |
| `semantic_db_undo_last_known_good_entries` | 5,335 |
| `canonical_query.immutable_hits` | 5,007 |
| `callable_body_query_dependency_replay_edges` | 4,999 |
| `callable_body_session_dependency_replay_edges` | 4,999 |
| `semantic_db_undo_dependency_reverse_entries` | 3,484 |
| `generic_inference_constraints_visited` | 2,886 |
| `canonical_query.ready_eligible` | 2,795 |
| `canonical_query.rejected` | 2,474 |
| `flow_fixpoint_entries_visited` | 2,136 |
| `canonical_query_rejected_unsupported_query_kind` | 2,068 |
| `generic_inference_constraints_generated` | 1,935 |
| `generic_inference_solve_calls` | 1,690 |
| `flow_states_joined` | 1,154 |
| `generic_inference_constraints_requeued` | 947 |
| `generic_conformance_proof_attempts` | 945 |
| `type_substitution_nodes_rebuilt` | 859 |
| `relation_hit_assumption_hashes` | 795 |
| `generic_conformance_proof_queries` | 789 |
| `generic_inference_sessions` | 782 |
| `type_relation_assignability_checks` | 703 |
| `type_substitution_summary_hits` | 654 |
| `flow_join_calls` | 543 |
| `flow_widen_bindings_visited` | 516 |
| `callable_body_declaration_contract_currentness_checks` | 379 |
| `callable_body_declaration_contract_observations` | 379 |
| `callable_body_fingerprint_calls` | 379 |
| `callable_body_fingerprint_initial_calls` | 379 |
| `callable_body_requests` | 379 |
| `callable_body_recomputed` | 362 |
| `flow_fixpoint_key_builds` | 344 |
| `canonical_query_rejected_negative_local_candidate_set` | 326 |
| `flow_facts_visited` | 309 |
| `type_substitution_summary_computations` | 180 |
| `relation_scoped_cache_hits` | 97 |
| `generic_conformance_derived_proofs` | 96 |
| `flow_loop_probes` | 86 |
| `flow_widen_calls` | 86 |
| `trait_surfaces_examined` | 76 |
| `canonical_query_rejected_final_aggregate_mismatch` | 73 |
| `relation_scoped_cache_misses` | 73 |
| `semantic_db_undo_module_key_entries` | 57 |
| `callable_body_initial_convergence_admissions` | 53 |
| `semantic_reverse_closure_edges_considered` | 51 |
| `semantic_reverse_closure_nodes_visited` | 51 |
| `type_substitution_subtrees_skipped` | 50 |
| `semantic_callable_body_downstream_pass_queries` | 36 |
| `semantic_callable_body_module_pass_queries` | 28 |
| `semantic_reverse_closure_seeds` | 24 |
| `callable_body_direct_reuse` | 17 |
| `canonical_query_rejected_mutable_dependency` | 7 |
| `callable_body_initial_convergence_rounds` | 4 |
| `prior_object_read_count` | 3 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 945 | 1,045 | 1.106 | 2 |
| `generic_inference_constraints_per_solve` | 1,690 | 3,740 | 2.213 | 8 |
