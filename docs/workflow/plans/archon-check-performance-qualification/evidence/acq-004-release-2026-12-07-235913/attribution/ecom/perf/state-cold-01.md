# Archon performance report summary

- Run: `archon.check.ecom.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `89fa9338f45d5be29527602568db8453853e3abb`
- Recorder elapsed: **21,810.016 ms**
- Spans: **14044**
- Query metric rows: **2509**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `incremental_graph.canonicalization` | 3 | 8,882.882 | 8,882.882 | 4,508.856 |
| `archon.root_action` | 1 | 19,459.961 | 3,650.830 | 19,459.961 |
| `semantic.update.callable_signatures` | 4 | 1,544.265 | 1,544.265 | 634.375 |
| `callable_body.checker` | 1183 | 1,272.234 | 1,272.234 | 59.738 |
| `universe_artifact.section_validation` | 1 | 1,185.969 | 1,185.969 | 1,185.969 |
| `semantic.update.conformances` | 4 | 870.186 | 870.186 | 442.719 |
| `archon.toolchain_load.universe` | 1 | 2,193.521 | 823.091 | 2,193.521 |
| `package.dependency_admission` | 4 | 530.827 | 530.827 | 407.096 |
| `callable_body.post_checker` | 1183 | 449.058 | 449.058 | 3.200 |
| `semantic.update.source_index` | 4 | 403.495 | 403.495 | 220.659 |
| `semantic.update.static_definitions` | 4 | 320.797 | 320.797 | 197.326 |
| `semantic.update.callable_bodies.initial.first_pass` | 4 | 1,461.680 | 197.616 | 553.799 |
| `semantic.update.callable_bodies.downstream` | 4 | 186.024 | 186.024 | 108.962 |
| `semantic.update.snapshot_publication` | 4 | 130.420 | 130.420 | 47.759 |
| `universe_artifact.relocation` | 1 | 128.279 | 128.279 | 128.279 |
| `semantic.update.declaration_surfaces` | 4 | 109.614 | 109.614 | 37.636 |
| `package.capture.total` | 4 | 15,193.418 | 96.870 | 6,610.213 |
| `archon.command` | 1 | 21,808.549 | 96.061 | 21,808.549 |
| `semantic.session_init` | 4 | 88.296 | 88.296 | 29.063 |
| `semantic.body_session.witness_plans` | 8 | 84.478 | 84.478 | 41.275 |
| `package.executable_finalize` | 4 | 80.247 | 80.247 | 35.425 |
| `semantic.update.formal_projection` | 4 | 73.562 | 73.562 | 53.347 |
| `archon.toolchain_load.universe_digest` | 1 | 57.736 | 57.736 | 57.736 |
| `package.check` | 1 | 2,358.185 | 54.636 | 2,358.185 |
| `universe_artifact.container_validation` | 1 | 49.607 | 49.607 | 49.607 |
| `package.query_freeze` | 4 | 37.435 | 37.435 | 13.502 |
| `semantic.body_session.effective_signature_publication` | 995 | 36.889 | 36.889 | 0.530 |
| `semantic.update.module_initializers` | 4 | 36.763 | 36.763 | 24.282 |
| `source_discovery` | 4 | 34.880 | 34.880 | 16.246 |
| `semantic.update.total` | 4 | 5,938.776 | 34.504 | 2,013.837 |
| `callable_body.dependency_replay.session` | 504 | 28.785 | 28.785 | 0.489 |
| `package.graph_realization` | 1 | 26.912 | 26.912 | 26.912 |
| `semantic.update.callable_bodies.initial.main` | 4 | 25.170 | 25.170 | 15.785 |
| `callable_body.preparation` | 1215 | 66.593 | 24.956 | 1.751 |
| `callable_body.dependency_replay.query` | 1215 | 24.544 | 24.544 | 0.875 |
| `callable_body.reuse_validation` | 720 | 16.327 | 16.327 | 0.329 |
| `callable_body.recompute_lifecycle` | 1183 | 1,737.302 | 16.010 | 61.325 |
| `semantic.update.generic_headers` | 4 | 14.901 | 14.901 | 9.067 |
| `semantic.update.dependency_graphs` | 4 | 14.256 | 14.256 | 5.093 |
| `callable_body.fingerprint` | 1215 | 14.223 | 14.223 | 0.141 |
| `semantic.update.declarations` | 4 | 14.128 | 14.128 | 5.258 |
| `callable_body.wake_roots` | 34 | 14.012 | 14.012 | 3.756 |
| `semantic.update.callable_bodies.initial.convergence` | 4 | 584.222 | 13.915 | 343.831 |
| `package.dependency_fingerprints` | 4 | 13.832 | 13.832 | 4.263 |
| `semantic.update.callable_bodies.initial.setup` | 4 | 84.141 | 10.608 | 46.213 |
| `semantic.update.diagnostics` | 4 | 8.971 | 8.971 | 3.575 |
| `semantic.update.structural_shards` | 4 | 8.166 | 8.166 | 2.413 |
| `semantic.body_session.revalidation` | 464 | 1,053.521 | 7.945 | 62.442 |
| `compilation` | 4 | 6,033.259 | 7.269 | 2,038.874 |
| `link` | 4 | 6.967 | 6.967 | 3.203 |
| `universe_artifact.file_read` | 1 | 6.574 | 6.574 | 6.574 |
| `package.documentation` | 3 | 5.960 | 5.960 | 2.512 |
| `callable_body.request` | 1215 | 1,825.131 | 4.909 | 61.991 |
| `semantic.update.module_publication_prep` | 4 | 4.891 | 4.891 | 2.272 |
| `semantic.update.effects` | 4 | 4.648 | 4.648 | 1.794 |
| `vm.kernel` | 3 | 3.340 | 3.340 | 2.907 |
| `semantic.body_session.generic_barrier` | 8 | 9.657 | 2.641 | 3.413 |
| `semantic.body_session.validation_publication` | 1213 | 39.352 | 2.463 | 0.531 |
| `semantic.update.module_bindings` | 4 | 1.977 | 1.977 | 1.107 |
| `callable_body.declaration_contract` | 216 | 1.967 | 1.967 | 0.024 |
| `semantic.body_session.witness_revalidation` | 70 | 78.718 | 1.835 | 5.625 |
| `semantic.update.inputs` | 4 | 1.706 | 1.706 | 0.595 |
| `callable_body.contract_currentness` | 1214 | 0.903 | 0.903 | 0.008 |
| `semantic.body_session.field_lifecycle` | 14 | 0.804 | 0.804 | 0.183 |
| `archon.dependency_resolution` | 1 | 0.668 | 0.668 | 0.668 |
| `archon.project_discovery` | 2 | 0.488 | 0.488 | 0.392 |
| `semantic.update.advisory` | 4 | 0.175 | 0.175 | 0.060 |
| `semantic.update.invalidation` | 4 | 0.103 | 0.103 | 0.029 |
| `archon.toolchain_load.total` | 1 | 2,251.371 | 0.073 | 2,251.371 |
| `archon.toolchain_load.definition` | 1 | 0.041 | 0.041 | 0.041 |
| `semantic.update.module_bodies` | 4 | 238.634 | 0.007 | 126.193 |
| `package.incremental_graph` | 3 | 8,882.887 | 0.004 | 4,508.859 |
| `semantic.update.callable_bodies.initial` | 4 | 2,155.218 | 0.004 | 840.412 |
| `semantic.body_session.conformance_settlement` | 3 | 0.003 | 0.003 | 0.001 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **21,808.549 ms**
- Recorder time outside root spans: **1.467 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_body` | 720 | 32 | 0 | 1181 | 223 | 1,361.671 | 61.293 |
| `callable_declaration_contract` | 4427 | 2826 | 0 | 1734 | 0 | 1,028.082 | 3.521 |
| `field_signature` | 93 | 0 | 0 | 93 | 0 | 182.874 | 2.921 |
| `effective_witness_route` | 488 | 244 | 0 | 244 | 0 | 40.972 | 1.211 |
| `static_constant` | 125 | 0 | 0 | 125 | 125 | 36.359 | 1.456 |
| `attribute_argument` | 89 | 0 | 0 | 89 | 0 | 29.054 | 0.509 |
| `linked_name` | 1819 | 0 | 0 | 1819 | 0 | 22.532 | 0.455 |
| `declaration_surface` | 473 | 0 | 0 | 473 | 17 | 15.061 | 1.198 |
| `callable_signature` | 1019 | 0 | 0 | 2729 | 995 | 13.192 | 0.229 |
| `generic_conformance` | 90 | 0 | 0 | 96 | 0 | 9.016 | 1.497 |
| `module_behavior_route` | 988 | 0 | 0 | 988 | 0 | 8.334 | 0.085 |
| `source_formal_attachment` | 759 | 0 | 0 | 759 | 0 | 7.742 | 0.311 |
| `callable_definition` | 1071 | 120 | 0 | 951 | 0 | 6.748 | 0.047 |
| `checked_static_body` | 10 | 0 | 0 | 5 | 0 | 4.979 | 4.904 |
| `unlinked_interface` | 137 | 0 | 0 | 137 | 0 | 4.646 | 0.256 |
| `hierarchy_edge` | 408 | 0 | 0 | 408 | 0 | 3.243 | 0.085 |
| `declaration_shell` | 1109 | 697 | 0 | 412 | 0 | 2.165 | 0.066 |
| `constructor_initialization` | 432 | 0 | 0 | 432 | 0 | 2.098 | 0.016 |
| `module_static_bindings` | 685 | 506 | 0 | 179 | 42 | 1.938 | 0.112 |
| `associated_surface` | 408 | 0 | 0 | 408 | 0 | 1.910 | 0.040 |
| `data_declaration` | 283 | 0 | 0 | 283 | 0 | 1.475 | 0.036 |
| `attribute_publication` | 37 | 0 | 0 | 37 | 0 | 1.081 | 0.097 |
| `source_structure` | 97 | 0 | 0 | 97 | 0 | 0.818 | 0.068 |
| `module_static_binding_catalog` | 137 | 0 | 0 | 137 | 0 | 0.613 | 0.021 |
| `enum_declaration` | 78 | 0 | 0 | 78 | 0 | 0.576 | 0.032 |
| `linked_interface` | 3310 | 3173 | 0 | 137 | 0 | 0.517 | 0.016 |
| `parsed_module` | 137 | 0 | 0 | 137 | 0 | 0.483 | 0.009 |
| `enum_requirements` | 78 | 0 | 0 | 78 | 0 | 0.411 | 0.013 |
| `public_export` | 54 | 0 | 0 | 54 | 0 | 0.403 | 0.015 |
| `trait_surface` | 598 | 424 | 0 | 16 | 0 | 0.220 | 0.022 |
| `static_definition` | 5 | 0 | 0 | 5 | 0 | 0.126 | 0.108 |
| `trait_header` | 16 | 0 | 0 | 16 | 0 | 0.069 | 0.007 |
| `conformance_dispatch` | 243 | 243 | 0 | 243 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 137 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 17 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 32 | 38 | 182.829 | 34.110 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrinker }` | `` | 6 | 5 | 123.093 | 61.293 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 23 | 24 | 115.501 | 11.884 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 42 | 42 | 94.096 | 23.815 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.search }` | `` | 11 | 10 | 69.708 | 30.733 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 34 | 34 | 65.421 | 2.347 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 159 | 42 | 58.210 | 2.712 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: harness }` | `` | 78 | 27 | 57.177 | 2.614 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 35 | 42 | 54.695 | 7.027 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: query }` | `` | 159 | 79 | 54.531 | 2.584 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.dynamic }` | `` | 87 | 38 | 49.965 | 3.020 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 18 | 27 | 44.369 | 8.077 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 57 | 19 | 43.323 | 2.594 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: manufacturing }` | `` | 13 | 13 | 40.486 | 11.475 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: simulation }` | `` | 12 | 10 | 38.723 | 7.010 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: engine.shrink_pass }` | `` | 56 | 20 | 37.243 | 2.683 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: assertions }` | `` | 36 | 18 | 36.801 | 2.933 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: registration }` | `` | 97 | 40 | 32.417 | 3.521 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: gen }` | `` | 37 | 14 | 31.664 | 2.663 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.example }` | `` | 42 | 14 | 29.482 | 2.355 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: parcel }` | `` | 68 | 31 | 28.739 | 2.702 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: commercial_units }` | `` | 48 | 22 | 26.317 | 2.537 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 33 | 46 | 24.680 | 3.765 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: workflows }` | `` | 8 | 7 | 24.505 | 4.762 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: fixtures }` | `` | 8 | 8 | 24.354 | 6.142 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: core.assume }` | `` | 33 | 11 | 24.309 | 2.647 |
| `effective_witness_route` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 246 | 123 | 23.104 | 1.211 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: suite }` | `` | 34 | 12 | 22.799 | 2.954 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.provider }` | `` | 11 | 11 | 21.648 | 2.110 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: production_measure }` | `` | 13 | 16 | 21.313 | 5.113 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2699402376)), path: legacy }` | `` | 10 | 10 | 19.855 | 4.296 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 24 | 24 | 19.393 | 3.077 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.data }` | `` | 8 | 8 | 18.006 | 2.921 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: strategies.collections }` | `` | 5 | 10 | 17.864 | 4.661 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3855472560)), path: standard.kinds }` | `` | 38 | 159 | 17.407 | 1.282 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: property.property }` | `` | 40 | 17 | 17.297 | 2.696 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: report_packs }` | `` | 22 | 11 | 17.191 | 2.392 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(4282994612)), path: choices.edge }` | `` | 33 | 11 | 17.062 | 2.576 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: generated_properties }` | `` | 16 | 8 | 16.445 | 2.511 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(3681796766)), path: properties }` | `` | 2 | 2 | 16.426 | 11.557 |

## Counters

| Counter | Value |
|---|---:|
| `type_store_intern_requests` | 255,910 |
| `type_store_intern_hits` | 244,318 |
| `type_normalization_calls` | 66,522 |
| `conformance_contributions_examined` | 39,940 |
| `flow_bindings_visited` | 39,742 |
| `type_relation_memo_misses` | 38,353 |
| `type_relation_pairs_evaluated` | 38,353 |
| `type_relation_steps` | 38,353 |
| `type_substitution_nodes_visited` | 25,127 |
| `type_relation_subtype_checks` | 24,840 |
| `conformance_bucket_reads` | 23,308 |
| `semantic_db_undo_dependency_entries` | 21,711 |
| `canonical_query.immutable_hits` | 15,505 |
| `flow_fixpoint_entries_visited` | 14,653 |
| `canonical_query.total_rows_examined` | 13,459 |
| `semantic_db_undo_dependency_forward_entries` | 13,459 |
| `semantic_db_undo_product_entries` | 13,459 |
| `semantic_db_undo_query_state_entries` | 13,459 |
| `semantic_db_undo_last_known_good_entries` | 13,305 |
| `flow_fields_visited` | 12,652 |
| `type_store_intern_misses` | 11,592 |
| `callable_body_query_dependency_replay_edges` | 11,563 |
| `callable_body_session_dependency_replay_edges` | 11,563 |
| `semantic_db_undo_dependency_reverse_entries` | 8,252 |
| `canonical_query.ready_eligible` | 7,098 |
| `canonical_query.rejected` | 5,944 |
| `generic_inference_constraints_visited` | 5,467 |
| `flow_states_joined` | 5,002 |
| `canonical_query_rejected_unsupported_query_kind` | 4,571 |
| `relation_hit_assumption_hashes` | 4,158 |
| `generic_inference_constraints_generated` | 3,886 |
| `generic_inference_solve_calls` | 3,692 |
| `generic_conformance_proof_attempts` | 3,086 |
| `flow_widen_bindings_visited` | 2,964 |
| `generic_conformance_proof_queries` | 2,728 |
| `type_relation_assignability_checks` | 2,719 |
| `flow_join_calls` | 2,391 |
| `trait_surfaces_examined` | 1,797 |
| `generic_inference_sessions` | 1,649 |
| `flow_fixpoint_key_builds` | 1,632 |
| `generic_inference_constraints_requeued` | 1,577 |
| `flow_facts_visited` | 1,547 |
| `callable_body_fingerprint_calls` | 1,215 |
| `callable_body_fingerprint_initial_calls` | 1,215 |
| `callable_body_requests` | 1,215 |
| `callable_body_declaration_contract_currentness_checks` | 1,214 |
| `callable_body_declaration_contract_observations` | 1,214 |
| `canonical_query_rejected_negative_local_candidate_set` | 1,208 |
| `callable_body_recomputed` | 1,181 |
| `type_substitution_nodes_rebuilt` | 1,023 |
| `type_substitution_summary_hits` | 697 |
| `flow_loop_probes` | 413 |
| `flow_widen_calls` | 403 |
| `type_substitution_summary_computations` | 294 |
| `semantic_reverse_closure_nodes_visited` | 293 |
| `semantic_reverse_closure_seeds` | 243 |
| `callable_body_declaration_contract_acquisitions` | 216 |
| `generic_conformance_derived_proofs` | 213 |
| `callable_body_initial_convergence_admissions` | 189 |
| `semantic_db_undo_module_key_entries` | 184 |
| `semantic_callable_body_downstream_pass_queries` | 157 |
| `canonical_query_rejected_final_aggregate_mismatch` | 135 |
| `relation_scoped_cache_hits` | 99 |
| `compiler_modules_lowered` | 97 |
| `semantic_reverse_closure_edges_considered` | 97 |
| `relation_scoped_cache_misses` | 81 |
| `semantic_callable_body_module_pass_queries` | 66 |
| `type_substitution_subtrees_skipped` | 50 |
| `callable_body_direct_reuse` | 32 |
| `canonical_query_rejected_mutable_dependency` | 30 |
| `runtime_type_environment_intern_requests` | 12 |
| `callable_body_initial_convergence_rounds` | 10 |
| `runtime_type_environment_entries_created` | 9 |
| `runtime_specialization_requests` | 6 |
| `runtime_binding_recipe_requests` | 3 |
| `runtime_specialization_cache_hits` | 3 |
| `runtime_specialization_cache_misses` | 3 |
| `runtime_type_adapter_constructions` | 3 |
| `callable_body_blocked` | 2 |

## Timed distributions

| Distribution | Count | Sum ms | Avg µs | Max ms |
|---|---:|---:|---:|---:|
| `incremental_graph.dependency_conversion_ns` | 5,232 | 3,314.463 | 633.498 | 9.053 |
| `incremental_graph.node_capture_ns` | 5,232 | 8,531.372 | 1,630.614 | 33.705 |
| `incremental_graph.stable_query_key_ns` | 5,280 | 5,263.077 | 996.795 | 33.704 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 3,086 | 3,328 | 1.078 | 2 |
| `generic_inference_constraints_per_solve` | 3,692 | 8,253 | 2.235 | 8 |
| `incremental_graph.dependencies_per_node` | 5,232 | 3,909 | 0.747 | 10 |
