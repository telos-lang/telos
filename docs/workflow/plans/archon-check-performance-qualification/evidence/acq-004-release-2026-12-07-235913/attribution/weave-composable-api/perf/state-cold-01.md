# Archon performance report summary

- Run: `archon.check.weave-composable-api.state-cold.01`
- Workload: `check`
- Observability: `detailed`
- Source revision: `89fa9338f45d5be29527602568db8453853e3abb`
- Recorder elapsed: **6,132.465 ms**
- Spans: **11602**
- Query metric rows: **921**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `semantic.update.callable_signatures` | 1 | 1,914.550 | 1,914.550 | 1,914.550 |
| `universe_artifact.section_validation` | 1 | 1,261.649 | 1,261.649 | 1,261.649 |
| `callable_body.checker` | 907 | 729.574 | 729.574 | 15.481 |
| `archon.toolchain_load.universe` | 1 | 2,002.197 | 558.476 | 2,002.197 |
| `callable_body.post_checker` | 907 | 293.798 | 293.798 | 1.971 |
| `semantic.update.conformances` | 1 | 261.363 | 261.363 | 261.363 |
| `universe_artifact.relocation` | 1 | 125.134 | 125.134 | 125.134 |
| `archon.command` | 1 | 6,131.137 | 96.138 | 6,131.137 |
| `semantic.update.snapshot_publication` | 1 | 76.478 | 76.478 | 76.478 |
| `package.capture.total` | 1 | 3,957.349 | 72.467 | 3,957.349 |
| `semantic.update.callable_bodies.initial.first_pass` | 1 | 801.225 | 61.445 | 801.225 |
| `archon.toolchain_load.universe_digest` | 1 | 55.776 | 55.776 | 55.776 |
| `universe_artifact.container_validation` | 1 | 50.288 | 50.288 | 50.288 |
| `source_discovery` | 1 | 42.988 | 42.988 | 42.988 |
| `package.executable_finalize` | 1 | 38.927 | 38.927 | 38.927 |
| `semantic.update.callable_bodies.downstream` | 1 | 38.311 | 38.311 | 38.311 |
| `semantic.update.declaration_surfaces` | 1 | 31.666 | 31.666 | 31.666 |
| `callable_body.dependency_replay.session` | 391 | 29.706 | 29.706 | 0.439 |
| `callable_body.preparation` | 990 | 71.873 | 29.280 | 0.916 |
| `semantic.body_session.witness_plans` | 2 | 26.569 | 26.569 | 18.291 |
| `semantic.body_session.effective_signature_publication` | 649 | 26.124 | 26.124 | 0.264 |
| `callable_body.dependency_replay.query` | 990 | 25.383 | 25.383 | 0.558 |
| `semantic.session_init` | 1 | 25.086 | 25.086 | 25.086 |
| `semantic.update.callable_bodies.initial.convergence` | 1 | 510.577 | 23.394 | 510.577 |
| `semantic.body_session.revalidation` | 391 | 512.292 | 21.685 | 14.310 |
| `package.query_freeze` | 1 | 20.721 | 20.721 | 20.721 |
| `semantic.update.static_definitions` | 1 | 19.759 | 19.759 | 19.759 |
| `callable_body.reuse_validation` | 887 | 18.731 | 18.731 | 0.295 |
| `package.dependency_admission` | 1 | 14.864 | 14.864 | 14.864 |
| `callable_body.recompute_lifecycle` | 907 | 1,037.292 | 13.919 | 16.156 |
| `semantic.update.dependency_graphs` | 1 | 13.815 | 13.815 | 13.815 |
| `callable_body.fingerprint` | 990 | 12.238 | 12.238 | 0.054 |
| `semantic.update.total` | 1 | 3,741.562 | 11.348 | 3,741.562 |
| `callable_body.wake_roots` | 9 | 8.543 | 8.543 | 4.475 |
| `semantic.update.declarations` | 1 | 8.001 | 8.001 | 8.001 |
| `package.dependency_fingerprints` | 1 | 6.995 | 6.995 | 6.995 |
| `universe_artifact.file_read` | 1 | 6.649 | 6.649 | 6.649 |
| `semantic.update.structural_shards` | 1 | 5.906 | 5.906 | 5.906 |
| `semantic.update.diagnostics` | 1 | 4.961 | 4.961 | 4.961 |
| `link` | 1 | 4.783 | 4.783 | 4.783 |
| `callable_body.declaration_contract` | 496 | 4.363 | 4.363 | 0.047 |
| `semantic.update.callable_bodies.initial.main` | 1 | 4.216 | 4.216 | 4.216 |
| `package.check` | 1 | 3,976.313 | 4.099 | 3,976.313 |
| `compilation` | 1 | 3,789.093 | 3.820 | 3,789.093 |
| `callable_body.request` | 990 | 1,131.453 | 3.557 | 16.265 |
| `semantic.update.generic_headers` | 1 | 3.432 | 3.432 | 3.432 |
| `semantic.update.callable_bodies.initial.setup` | 1 | 26.768 | 2.757 | 26.768 |
| `semantic.update.module_publication_prep` | 1 | 2.598 | 2.598 | 2.598 |
| `semantic.update.effects` | 1 | 2.367 | 2.367 | 2.367 |
| `semantic.body_session.field_lifecycle` | 5 | 2.165 | 2.165 | 0.490 |
| `semantic.body_session.validation_publication` | 990 | 28.114 | 1.991 | 0.272 |
| `semantic.update.module_initializers` | 1 | 1.496 | 1.496 | 1.496 |
| `semantic.body_session.witness_revalidation` | 56 | 53.361 | 1.492 | 5.096 |
| `semantic.body_session.generic_barrier` | 2 | 5.721 | 1.247 | 5.720 |
| `semantic.update.source_index` | 1 | 0.969 | 0.969 | 0.969 |
| `semantic.update.inputs` | 1 | 0.860 | 0.860 | 0.860 |
| `callable_body.contract_currentness` | 990 | 0.610 | 0.610 | 0.006 |
| `archon.project_discovery` | 2 | 0.431 | 0.431 | 0.358 |
| `semantic.update.formal_projection` | 1 | 0.390 | 0.390 | 0.390 |
| `semantic.update.module_bindings` | 1 | 0.304 | 0.304 | 0.304 |
| `archon.dependency_resolution` | 1 | 0.149 | 0.149 | 0.149 |
| `semantic.update.advisory` | 1 | 0.148 | 0.148 | 0.148 |
| `archon.toolchain_load.total` | 1 | 2,058.088 | 0.059 | 2,058.088 |
| `archon.toolchain_load.definition` | 1 | 0.057 | 0.057 | 0.057 |
| `semantic.update.invalidation` | 1 | 0.048 | 0.048 | 0.048 |
| `archon.root_action` | 1 | 3,976.331 | 0.018 | 3,976.331 |
| `semantic.update.module_bodies` | 1 | 47.673 | 0.003 | 47.673 |
| `package.graph_realization` | 1 | 0.001 | 0.001 | 0.001 |
| `semantic.update.callable_bodies.initial` | 1 | 1,342.787 | 0.001 | 1,342.787 |
| `semantic.body_session.conformance_settlement` | 1 | 0.001 | 0.001 | 0.001 |
| `universe_artifact.publication` | 1 | 0.001 | 0.001 | 0.001 |

## Recorder coverage

- Root-span union: **6,131.137 ms**
- Recorder time outside root spans: **1.328 ms**

## Semantic query totals

Detailed reports may contain many attribution rows for the same query kind; this table aggregates them before ranking.

| Query kind | Requests | Direct reuse | Revalidated | Recomputed | Invalidated | Recompute ms | Max recompute ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| `callable_declaration_contract` | 2420 | 1544 | 0 | 844 | 0 | 1,324.408 | 7.356 |
| `callable_body` | 887 | 83 | 0 | 907 | 238 | 904.905 | 16.145 |
| `field_signature` | 157 | 0 | 0 | 157 | 0 | 332.308 | 6.383 |
| `declaration_surface` | 185 | 0 | 0 | 185 | 6 | 25.937 | 2.349 |
| `linked_name` | 891 | 0 | 0 | 891 | 0 | 14.057 | 0.061 |
| `callable_signature` | 628 | 0 | 0 | 1493 | 649 | 10.772 | 0.086 |
| `effective_witness_route` | 152 | 76 | 0 | 76 | 0 | 9.304 | 0.259 |
| `generic_conformance` | 92 | 0 | 0 | 93 | 0 | 8.620 | 0.421 |
| `unlinked_interface` | 52 | 0 | 0 | 52 | 0 | 7.258 | 4.487 |
| `hierarchy_edge` | 167 | 0 | 0 | 167 | 0 | 2.387 | 0.068 |
| `callable_definition` | 318 | 70 | 0 | 248 | 0 | 1.795 | 0.027 |
| `module_behavior_route` | 165 | 0 | 0 | 165 | 0 | 1.781 | 0.031 |
| `constructor_initialization` | 173 | 0 | 0 | 173 | 0 | 1.164 | 0.054 |
| `declaration_shell` | 966 | 792 | 0 | 174 | 0 | 0.999 | 0.017 |
| `associated_surface` | 167 | 0 | 0 | 167 | 0 | 0.982 | 0.092 |
| `data_declaration` | 64 | 0 | 0 | 64 | 0 | 0.425 | 0.037 |
| `checked_static_body` | 14 | 0 | 0 | 7 | 0 | 0.376 | 0.142 |
| `module_static_bindings` | 260 | 208 | 0 | 52 | 0 | 0.246 | 0.014 |
| `parsed_module` | 52 | 0 | 0 | 52 | 0 | 0.216 | 0.011 |
| `linked_interface` | 1972 | 1920 | 0 | 52 | 0 | 0.198 | 0.010 |
| `module_static_binding_catalog` | 52 | 0 | 0 | 52 | 0 | 0.191 | 0.011 |
| `static_definition` | 8 | 0 | 0 | 8 | 0 | 0.085 | 0.041 |
| `enum_declaration` | 8 | 0 | 0 | 8 | 0 | 0.078 | 0.016 |
| `enum_requirements` | 8 | 0 | 0 | 8 | 0 | 0.061 | 0.019 |
| `trait_surface` | 271 | 52 | 0 | 4 | 0 | 0.052 | 0.017 |
| `trait_header` | 4 | 0 | 0 | 4 | 0 | 0.038 | 0.017 |
| `conformance_dispatch` | 87 | 87 | 0 | 87 | 0 | 0.000 | 0.000 |
| `conformance_candidate_catalog` | 0 | 0 | 0 | 52 | 0 | 0.000 | 0.000 |
| `trait_dispatch_bucket` | 0 | 0 | 0 | 5 | 0 | 0.000 | 0.000 |

## Hottest semantic attribution rows

Top 40 detailed rows ranked by measured recomputation time.

| Query kind | Scope | Module | Entity | Requests | Recomputed | Recompute ms | Max ms |
|---|---|---|---|---:|---:|---:|---:|
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 126 | 63 | 140.752 | 2.927 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 141 | 50 | 110.833 | 7.356 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 29 | 29 | 99.563 | 16.145 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 144 | 53 | 85.377 | 2.960 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 43 | 43 | 79.250 | 9.272 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 67 | 67 | 76.890 | 8.261 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 64 | 65 | 76.260 | 9.774 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 121 | 44 | 74.014 | 2.728 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 26 | 26 | 71.376 | 6.462 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.snapshot }` | `` | 120 | 46 | 65.506 | 2.861 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.buses }` | `` | 78 | 26 | 64.071 | 3.265 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 81 | 27 | 58.645 | 2.712 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 83 | 27 | 58.166 | 2.564 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 19 | 21 | 56.429 | 14.718 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 58 | 61 | 54.285 | 5.942 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 75 | 25 | 52.979 | 2.693 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 93 | 34 | 51.250 | 2.632 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.retry }` | `` | 75 | 27 | 46.173 | 2.760 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 110 | 42 | 45.723 | 2.806 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 77 | 28 | 45.253 | 2.539 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.multimethod }` | `` | 13 | 13 | 40.938 | 6.383 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.registry }` | `` | 69 | 26 | 38.189 | 2.484 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.type_text }` | `` | 48 | 16 | 37.908 | 2.793 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: instruments }` | `` | 60 | 21 | 37.883 | 2.491 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: support.lru }` | `` | 45 | 15 | 36.691 | 2.842 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.memoize }` | `` | 44 | 45 | 36.316 | 2.732 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.method_index }` | `` | 31 | 31 | 34.890 | 4.676 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 16 | 16 | 32.458 | 2.337 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.breaker }` | `` | 16 | 16 | 31.652 | 2.264 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.doubles }` | `` | 59 | 22 | 31.229 | 2.881 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: layers }` | `` | 96 | 69 | 31.148 | 1.315 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 33 | 11 | 29.756 | 3.555 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.limiter }` | `` | 15 | 15 | 29.755 | 2.462 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: testing.checked }` | `` | 37 | 36 | 28.532 | 4.055 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.contracts }` | `` | 13 | 13 | 27.502 | 2.743 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: dispatch.delegation }` | `` | 13 | 13 | 27.374 | 6.011 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: transform }` | `` | 20 | 10 | 26.963 | 4.053 |
| `field_signature` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: intercept.histogram }` | `` | 13 | 13 | 24.125 | 2.187 |
| `callable_declaration_contract` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.surface_compat }` | `` | 46 | 18 | 23.548 | 2.730 |
| `callable_body` | `workspace` | `ModuleId { project: Resolved(ResolvedProjectId(2211447827)), path: mirror.mirror }` | `` | 35 | 35 | 23.096 | 2.715 |

## Counters

| Counter | Value |
|---|---:|
| `conformance_contributions_examined` | 184,109 |
| `type_store_intern_requests` | 151,957 |
| `type_store_intern_hits` | 146,350 |
| `flow_bindings_visited` | 24,099 |
| `type_normalization_calls` | 21,478 |
| `type_relation_memo_misses` | 19,114 |
| `type_relation_pairs_evaluated` | 19,114 |
| `type_relation_steps` | 19,114 |
| `flow_fixpoint_entries_visited` | 17,978 |
| `type_relation_subtype_checks` | 12,920 |
| `callable_body_query_dependency_replay_edges` | 12,023 |
| `callable_body_session_dependency_replay_edges` | 12,023 |
| `flow_fields_visited` | 10,994 |
| `semantic_db_undo_dependency_entries` | 8,886 |
| `conformance_bucket_reads` | 6,536 |
| `type_store_intern_misses` | 5,607 |
| `canonical_query.total_rows_examined` | 5,354 |
| `semantic_db_undo_dependency_forward_entries` | 5,354 |
| `semantic_db_undo_product_entries` | 5,354 |
| `semantic_db_undo_query_state_entries` | 5,354 |
| `semantic_db_undo_last_known_good_entries` | 5,297 |
| `type_substitution_nodes_visited` | 4,986 |
| `canonical_query.immutable_hits` | 4,008 |
| `flow_states_joined` | 3,725 |
| `semantic_db_undo_dependency_reverse_entries` | 3,532 |
| `flow_widen_bindings_visited` | 2,978 |
| `canonical_query.ready_eligible` | 2,973 |
| `canonical_query.rejected` | 2,192 |
| `relation_hit_assumption_hashes` | 2,153 |
| `flow_fixpoint_key_builds` | 2,010 |
| `flow_join_calls` | 1,827 |
| `type_relation_assignability_checks` | 1,488 |
| `canonical_query_rejected_unsupported_query_kind` | 1,294 |
| `generic_inference_solve_calls` | 1,163 |
| `generic_inference_constraints_visited` | 1,155 |
| `generic_conformance_proof_attempts` | 995 |
| `callable_body_declaration_contract_currentness_checks` | 990 |
| `callable_body_declaration_contract_observations` | 990 |
| `callable_body_fingerprint_calls` | 990 |
| `callable_body_fingerprint_initial_calls` | 990 |
| `callable_body_requests` | 990 |
| `generic_inference_constraints_generated` | 975 |
| `callable_body_recomputed` | 907 |
| `generic_conformance_proof_queries` | 887 |
| `canonical_query_rejected_negative_local_candidate_set` | 763 |
| `trait_surfaces_examined` | 686 |
| `generic_inference_sessions` | 591 |
| `flow_loop_probes` | 505 |
| `flow_widen_calls` | 500 |
| `callable_body_declaration_contract_acquisitions` | 496 |
| `flow_facts_visited` | 421 |
| `callable_body_initial_convergence_admissions` | 321 |
| `semantic_reverse_closure_nodes_visited` | 242 |
| `semantic_callable_body_downstream_pass_queries` | 238 |
| `semantic_reverse_closure_edges_considered` | 235 |
| `generic_inference_constraints_requeued` | 174 |
| `type_substitution_summary_computations` | 166 |
| `relation_scoped_cache_misses` | 128 |
| `type_substitution_nodes_rebuilt` | 110 |
| `semantic_reverse_closure_seeds` | 87 |
| `callable_body_direct_reuse` | 83 |
| `canonical_query_rejected_final_aggregate_mismatch` | 80 |
| `semantic_db_undo_module_key_entries` | 66 |
| `canonical_query_rejected_mutable_dependency` | 55 |
| `relation_scoped_cache_hits` | 49 |
| `type_substitution_summary_hits` | 5 |
| `callable_body_initial_convergence_rounds` | 4 |
| `generic_conformance_derived_proofs` | 3 |
| `type_substitution_subtrees_skipped` | 3 |

## Scalar distributions

| Distribution | Count | Sum | Average | Max |
|---|---:|---:|---:|---:|
| `generic_conformance_nested_proof_depth` | 995 | 1,010 | 1.015 | 2 |
| `generic_inference_constraints_per_solve` | 1,163 | 2,094 | 1.801 | 7 |
